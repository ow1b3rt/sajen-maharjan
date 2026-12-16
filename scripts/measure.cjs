const fs = require('node:fs/promises');
const { chromium } = require('playwright');
const origin = process.env.TEST_ORIGIN || 'http://127.0.0.1:4368';

(async () => {
  const browser = await chromium.launch(process.env.BROWSER_PATH ? {executablePath:process.env.BROWSER_PATH} : {});
  try {
    const page = await browser.newPage({viewport:{width:1440,height:1000}});
    await page.addInitScript(() => {
      window.metrics = {layoutShift:0, wasm:[]};
      new PerformanceObserver(list => {
        for (const item of list.getEntries()) if (!item.hadRecentInput) window.metrics.layoutShift += item.value;
      }).observe({type:'layout-shift',buffered:true});
      new PerformanceObserver(list => {
        for (const item of list.getEntries()) window.metrics.lcp = item.startTime;
      }).observe({type:'largest-contentful-paint',buffered:true});
      const instantiate = WebAssembly.instantiateStreaming;
      WebAssembly.instantiateStreaming = async resource => {
        const start = performance.now();
        const result = await instantiate(resource);
        window.metrics.wasm.push({ms:performance.now()-start, memoryBytes:result.instance.exports.memory.buffer.byteLength});
        return result;
      };
    });
    const report = {};
    for (const path of ['/', '/articles/fourier-square-wave/', '/lab/fourier/', '/search/?q=wireless']) {
      await page.goto(origin + path);
      let interactionMs;
      if (path.startsWith('/lab/')) {
        const start = performance.now();
        await page.getByRole('button',{name:'Run experiment'}).click();
        await page.getByRole('status').filter({hasText:'8 harmonics'}).waitFor();
        interactionMs = performance.now()-start;
      }
      if (path.startsWith('/search/')) {
        await page.getByRole('status').filter({hasText:/result/}).waitFor();
        await page.evaluate(() => { window.searchStarted = performance.now(); });
        await page.getByRole('searchbox').fill('fourier');
        await page.getByRole('searchbox').press('Enter');
        await page.locator('#results').getByRole('link',{name:'Fourier synthesis'}).waitFor();
        interactionMs = await page.evaluate(() => performance.now()-window.searchStarted);
      }
      await page.waitForFunction(() => performance.getEntriesByName('first-contentful-paint').length > 0);
      report[path] = await page.evaluate(() => ({
        fcpMs:performance.getEntriesByName('first-contentful-paint')[0].startTime,
        lcpMs:window.metrics.lcp,
        cls:window.metrics.layoutShift,
        transferredBytes:[...performance.getEntriesByType('navigation'),...performance.getEntriesByType('resource')].reduce((total, entry) => total+entry.transferSize,0),
        wasm:window.metrics.wasm
      }));
      if (interactionMs) report[path].automatedInteractionMs = interactionMs;
    }
    await fs.mkdir('.qa',{recursive:true});
    await fs.writeFile('.qa/performance.json',JSON.stringify(report,null,2));
    console.log(JSON.stringify(report,null,2));
  } finally {await browser.close();}
})().catch(error => {console.error(error);process.exitCode=1;});
