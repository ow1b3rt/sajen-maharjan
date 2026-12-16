const { chromium } = require('playwright');
const fs = require('node:fs/promises');

(async () => {
  const browser = await chromium.launch(process.env.BROWSER_PATH ? {executablePath:process.env.BROWSER_PATH} : {});
  try {
    const page = await browser.newPage({viewport:{width:1200,height:630}});
    const image = await fs.readFile('assets/surface.svg','utf8');
    await page.setContent('<!doctype html><style>body{margin:0;background:#0b0e0a;color:#b3f579;font-family:monospace}main{box-sizing:border-box;display:grid;grid-template-columns:1fr 1fr;align-items:center;gap:40px;padding:64px;width:1200px;height:630px}h1{font-size:88px;letter-spacing:-.09em;line-height:.92;margin:20px 0}i{color:#ff786d;font-style:normal}p{color:#a3b39b;font-size:19px}svg{width:100%;height:auto;border:1px solid #45563a}</style><main><div><p>ENGINEERING &amp; RESEARCH</p><h1>Sajen<br>Maharjan<i>.</i></h1><p>Kathmandu, Nepal</p></div>' + image + '</main>');
    await page.screenshot({path:'assets/social.png'});
  } finally {await browser.close();}
})().catch(error => {console.error(error);process.exitCode=1;});
