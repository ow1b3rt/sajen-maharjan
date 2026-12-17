const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const { chromium } = require('playwright');
const axe = require('axe-core');

const origin = process.env.TEST_ORIGIN || 'http://127.0.0.1:4368';
let browser;
before(async () => {
  browser = await chromium.launch(process.env.BROWSER_PATH ? {executablePath: process.env.BROWSER_PATH} : {});
  await fs.mkdir('.qa', {recursive: true});
});
after(async () => { await browser?.close(); });

async function usingPage(options, run) {
  const context = await browser.newContext(options);
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => {
    if (message.type() === 'error' && !message.text().includes('Failed to load resource')) errors.push(message.text());
  });
  try {
    await run(page, context);
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }
}
async function checkAxe(page) {
  await page.evaluate(axe.source);
  const results = await page.evaluate(() => window.axe.run({runOnly: {type:'tag', values:['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa']}}));
  assert.deepEqual(results.violations.map(({id,nodes}) => ({id, locations:nodes.map(({target}) => target)})), []);
}

test('home, keyboard and responsive layout', async () => {
  await usingPage({reducedMotion:'reduce'}, async page => {
    for (const width of [360,390,768,1024,1440,1920]) {
      await page.setViewportSize({width,height:width < 600 ? 900 : 1000});
      const failed = [];
      const listener = response => { if (response.status() >= 400) failed.push(response.url()); };
      page.on('response', listener);
      await page.goto(origin + '/');
      assert.match(await page.locator('h1').innerText(), /Sajen\s+Maharjan/);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
      assert.deepEqual(failed, []);
      page.off('response', listener);
      await page.screenshot({path:'.qa/home-' + width + '.png', fullPage:true});
    }
    await page.keyboard.press('Tab');
    assert.equal(await page.evaluate(() => document.activeElement.textContent.trim()), 'Skip to content');
    await page.keyboard.press('Enter');
    assert.equal(new URL(page.url()).hash,'#main');
    await page.keyboard.press('Alt+/');
    await page.waitForURL('**/search/');
    await page.getByRole('status').filter({hasText:/results/}).waitFor();
    await page.getByRole('link', {name:'Projects', exact:true}).first().click();
    await page.getByRole('heading', {name:'Projects', exact:true}).waitFor();
    assert.equal(await page.getByRole('navigation',{name:'Primary'}).getByRole('link',{name:'Projects'}).getAttribute('aria-current'),'page');
    await checkAxe(page);
  });
});

test('article is complete without JavaScript and draft surfaces are excluded', async () => {
  await usingPage({javaScriptEnabled:false,viewport:{width:390,height:900}}, async page => {
    const url = origin + '/articles/fourier-square-wave/';
    await page.goto(url);
    await page.getByRole('heading',{name:'Why square waves overshoot'}).waitFor();
    assert.ok(await page.locator('math').count() >= 6);
    await page.locator('.listing pre').getByText('amplitude', {exact:false}).first().waitFor();
    await page.getByRole('cell',{name:'1.167980',exact:true}).waitFor();
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth),390);
    await page.getByRole('link',{name:'Interpret the peak'}).click();
    assert.equal(new URL(page.url()).hash,'#section-interpret-the-peak');
    await page.screenshot({path:'.qa/article-mobile.png',fullPage:true});
    await page.emulateMedia({media:'print'});
    assert.equal(await page.locator('.experiment').isVisible(),false);
    const response = await page.request.get(origin + '/articles/compression-notes/');
    assert.equal(response.status(),404);
    assert.match(await response.text(),/Page not found/);
    for (const path of ['/feed.xml','/sitemap.xml','/search-index.json']) {
      assert.doesNotMatch(await (await page.request.get(origin + path)).text(),/compression-notes|Editorial scaffold/);
    }
    const bib = await (await page.request.get(origin + '/research/wireless-relay/citation.bib')).text();
    assert.match(bib,/Dishan Shakya and Diwas Dahal/);
  });
});

test('code copy, article contents and responsive reading', async () => {
  await usingPage({permissions:['clipboard-read','clipboard-write'], viewport:{width:1440,height:1000}}, async page => {
    await page.goto(origin + '/articles/fourier-square-wave/');
    await page.getByRole('button',{name:'Copy code'}).click();
    await page.getByRole('status').filter({hasText:'Copied to clipboard.'}).waitFor();
    assert.match(await page.evaluate(() => navigator.clipboard.readText()),/const amplitude = sample\(x, n, 0\)/);
    await checkAxe(page);
    await page.screenshot({path:'.qa/article-desktop.png', fullPage:true});
  });
});

test('WASM search, filters, direct query and recovery from no results', async () => {
  await usingPage({viewport:{width:390,height:900}}, async page => {
    await page.goto(origin + '/search/?q=speech&kind=projects');
    await page.getByRole('status').filter({hasText:/\d+ results?/}).waitFor();
    assert.equal(await page.locator('#results a').first().innerText(), 'IsoNet');
    assert.ok(await page.locator('#results mark').count());
    const input = page.getByRole('searchbox');
    await input.fill('nothingwillmatch');
    await input.press('Enter');
    await page.getByRole('status').filter({hasText:'No matching records.'}).waitFor();
    await input.fill('');
    await input.press('Enter');
    await page.locator('select[name=topic]').selectOption('Networking');
    await page.locator('select[name=label]').selectOption('Research');
    await page.locator('#results').getByRole('link',{name:'FMTG wireless relay network'}).waitFor();
    await page.locator('select[name=sort]').selectOption('date');
    assert.match(decodeURIComponent(page.url()),/sort=date/);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth),390);
    await checkAxe(page);
    await page.screenshot({path:'.qa/search-mobile.png', fullPage:true});
  });
});

test('all four experiments, lazy loading and WASM failure recovery', async () => {
  await usingPage({viewport:{width:1024,height:900}}, async page => {
    for (const [id,value] of [['fourier',/8 harmonics.*1\.18/],['entropy',/14 bytes.*bits per byte/],['wireframe',/Yaw 34/],['compression',/22 → 6 bytes.*verified/]]) {
      const wasm = [];
      const listener = request => {if (request.url().includes('.wasm')) wasm.push(request.url());};
      page.on('request', listener);
      await page.goto(origin + '/lab/' + id + '/');
      assert.equal(wasm.length,0);
      await page.getByRole('button',{name:'Run experiment'}).click();
      await page.getByRole('status').filter({hasText:value}).waitFor({timeout:10000});
      assert.equal(wasm.length,1);
      page.off('request', listener);
      if (id === 'fourier') {
        await page.getByRole('slider').fill('32');
        await page.getByRole('status').filter({hasText:'32 harmonics'}).waitFor();
        await page.getByLabel('Waveform').selectOption('1');
        await page.getByRole('status').filter({hasText:/32 harmonics · triangle wave/}).waitFor();
        await checkAxe(page);
        await page.screenshot({path:'.qa/fourier-tablet.png', fullPage:true});
      }
      if (id === 'entropy') {
        await page.getByRole('textbox').fill('abcd');
        await page.getByRole('status').filter({hasText:'2.0000 bits per byte'}).waitFor();
        await page.getByLabel('Sample text').selectOption('runs');
        await page.getByRole('status').filter({hasText:/64 bytes · 2 unique · 1\.0000 bits per byte/}).waitFor();
        await page.getByLabel('Sample text').selectOption('alternating');
        assert.match(await page.getByRole('status').innerText(),/1\.0000 bits per byte/);
        await checkAxe(page);
        await page.setViewportSize({width:390,height:900});
        await page.screenshot({path:'.qa/entropy-mobile.png', fullPage:true});
        await page.setViewportSize({width:1024,height:900});
      }
      if (id === 'wireframe') {
        await page.getByRole('combobox',{name:'Projection',exact:true}).selectOption('1');
        await page.getByRole('status').filter({hasText:'Orthographic'}).waitFor();
        const marker = page.locator('.vertex-marker');
        const position = await marker.getAttribute('cx');
        const depth = await page.locator('.lab-metrics dd').nth(1).innerText();
        await page.getByRole('slider',{name:'Camera distance'}).fill('8');
        await page.waitForFunction(previous => document.querySelectorAll('.lab-metrics dd')[1].textContent !== previous, depth);
        assert.equal(await marker.getAttribute('cx'),position);
      }
      if (id === 'compression') {
        await page.getByRole('textbox').fill('ABAB');
        await page.getByRole('status').filter({hasText:/4 → 8 bytes.*200.0%.*5 bytes with mixed blocks.*verified/}).waitFor();
        await page.getByLabel('Sample text').selectOption('alternating');
        await page.getByRole('status').filter({hasText:/64 → 128 bytes.*65 bytes with mixed blocks/}).waitFor();
        await page.locator('.plot summary').click();
        await page.locator('.plot details pre').last().waitFor();
        assert.match(await page.locator('.plot details pre').last().innerText(), /Mixed blocks\s+3f 41 42/);
        await page.setViewportSize({width:390,height:900});
        await checkAxe(page);
        await page.screenshot({path:'.qa/compression-mobile.png', fullPage:true});
        await page.setViewportSize({width:1024,height:900});
      }
    }
    await page.route('**/wasm/fourier.wasm*', route => route.fulfill({status:503}));
    await page.goto(origin + '/lab/fourier/');
    await page.getByRole('button',{name:'Run experiment'}).click();
    await page.getByRole('status').filter({hasText:'WebAssembly could not load'}).waitFor();
    await page.unroute('**/wasm/fourier.wasm*');
    await page.getByRole('button',{name:'Retry experiment'}).click();
    await page.getByRole('status').filter({hasText:'8 harmonics'}).waitFor();
  });
});

test('home accessibility and responsive research metadata', async () => {
  await usingPage({viewport:{width:390,height:844}}, async page => {
    await page.goto(origin + '/');
    assert.match(await page.title(), /^Sajen Maharjan.*Kathmandu$/);
    const canonical = await page.locator('link[rel=canonical]').getAttribute('href');
    assert.equal(await page.locator('meta[property="og:url"]').getAttribute('content'),canonical);
    const graph = JSON.parse(await page.locator('script[type="application/ld+json"]').textContent())['@graph'];
    const person = graph.find(entry => entry['@type'] === 'Person');
    assert.equal(person.name,'Sajen Maharjan');
    assert.equal(graph.find(entry => entry['@type'] === 'ProfilePage').mainEntity['@id'],person['@id']);
    assert.deepEqual(person.worksFor.map(company => company.name),['Pragya Technologies','Enlighten Infosys']);
    await checkAxe(page);
    await page.goto(origin + '/research/isonet/');
    assert.equal(await page.locator('meta[name=citation_author]').count(),4);
    assert.match(await page.locator('meta[name=citation_doi]').getAttribute('content'),/2605\.14736/);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth),390);
    await checkAxe(page);
    await page.goto(origin + '/research/hall-effect-glove/');
    assert.equal(await page.locator('meta[property="og:type"]').getAttribute('content'),'article');
    assert.equal(await page.locator('meta[name=citation_volume]').getAttribute('content'),'10');
    assert.equal(await page.locator('meta[name=citation_firstpage]').getAttribute('content'),'96');
    assert.equal(await page.locator('meta[name=citation_lastpage]').getAttribute('content'),'102');
  });
});
