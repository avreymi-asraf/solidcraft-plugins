// See icons as the app shows them: each SVG at 64, 24 and 16 px, on a light and a dark theme
// background, with the dark theme's icon palette swapped in for the light one.
//   node preview_icons.js OUT.png icon1.svg [icon2.svg ...]      (needs Playwright with Chromium)
const { chromium } = require('playwright');
const fs = require('fs');

const files = process.argv.slice(3), out = process.argv[2];
// light role colour -> dark theme colour (crates/color/inputs/palette.toml)
const dark = {'#34465b': '#1f2021', '#e2e8ef': '#8da3c3', '#b8c3cf': '#6d81a2', '#8e9faf': '#546782',
              '#b9ddf8': '#4ea1dc', '#328bd3': '#3287d1', '#236ead': '#2976b8'};
const swap = s => s.replace(/#[0-9a-f]{6}/gi, h => dark[h.toLowerCase()] || h);
const uri = s => 'data:image/svg+xml;base64,' + Buffer.from(s).toString('base64');

let rows = '';
for (const [bg, fn] of [['#f4f6f9', s => s], ['#262a33', swap]]) {
  rows += `<div style="background:${bg};padding:10px;display:flex;gap:18px;align-items:end">`;
  for (const f of files) {
    const s = fn(fs.readFileSync(f, 'utf8'));
    for (const z of [64, 24, 16]) rows += `<img src="${uri(s)}" width="${z}" height="${z}">`;
    rows += '<span style="width:14px"></span>';
  }
  rows += '</div>';
}
(async () => {
  const b = await chromium.launch();
  const pg = await b.newPage({ deviceScaleFactor: 2 });
  await pg.setContent(`<body style="margin:0;display:inline-block">${rows}</body>`);
  await (await pg.$('body')).screenshot({ path: out });
  await b.close();
})();
