const release = document.body.dataset.release;
const encoder = new TextEncoder();
const modules = new Map();

function loadModule(name) {
  if (!modules.has(name)) {
    const request = (async () => {
      const response = await fetch('/wasm/' + name + '.wasm?v=' + release);
      if (!response.ok) throw new Error('Module request failed');
      const result = response.headers.get('content-type')?.includes('application/wasm')
        ? await WebAssembly.instantiateStreaming(response)
        : await WebAssembly.instantiate(await response.arrayBuffer());
      return result.instance.exports;
    })().catch(error => {
      modules.delete(name);
      throw error;
    });
    modules.set(name, request);
  }
  return modules.get(name);
}

document.addEventListener('keydown', event => {
  if (event.key !== '/' || !event.altKey || event.defaultPrevented || event.metaKey || event.ctrlKey ||
      event.target.closest?.('input, textarea, select, [contenteditable]')) return;
  event.preventDefault();
  const input = document.querySelector('.search-form input');
  if (input) input.focus();
  else location.assign('/search/');
});

for (const button of document.querySelectorAll('.copy')) {
  button.hidden = false;
  button.addEventListener('click', async () => {
    const listing = button.closest('.listing');
    const text = Array.from(listing.querySelectorAll('.code-line'), line => line.textContent).join('\n');
    const status = listing.querySelector('.copy-status');
    try {
      await navigator.clipboard.writeText(text);
      status.textContent = 'Copied to clipboard.';
    } catch {
      status.textContent = 'Clipboard unavailable. Select and copy the listing manually.';
    }
  });
}

const namespace = 'http://www.w3.org/2000/svg';
function svgElement(name, attributes) {
  const node = document.createElementNS(namespace, name);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value));
  return node;
}
function svgPlot(label, viewBox = '0 0 620 240') {
  return svgElement('svg', { viewBox, role: 'img', 'aria-label': label });
}
function polyline(svg, points, className) {
  svg.append(svgElement('polyline', { points, class: className, 'vector-effect': 'non-scaling-stroke' }));
}
function graphGrid(svg) {
  for (const x of [25, 167.5, 310, 452.5, 595]) polyline(svg, x + ',0 ' + x + ',240', 'axis');
  for (const y of [48, 84, 120, 156, 192]) polyline(svg, '0,' + y + ' 620,' + y, 'axis');
}
function labMetrics(entries) {
  const list = document.createElement('dl');
  list.className = 'lab-metrics';
  for (const [label, value] of entries) {
    const group = document.createElement('div');
    const term = document.createElement('dt');
    const detail = document.createElement('dd');
    term.textContent = label;
    detail.textContent = value;
    group.append(term, detail);
    list.append(group);
  }
  return list;
}
function writeInput(wasm, bytes) {
  if (bytes.length > 16384) throw new Error('Input limit exceeded');
  new Uint8Array(wasm.memory.buffer, wasm.input(), bytes.length).set(bytes);
}
function runFourier(wasm, values, plot) {
  const terms = Number(values.terms.value);
  const waveform = Number(values.waveform.value);
  const name = waveform === 0 ? 'square wave' : 'triangle wave';
  const points = Array.from({length: 621}, (_, index) => {
    const x = (index - 310) / 285 * Math.PI;
    return index + ',' + (120 - 72 * wasm.sample(x, terms, waveform)).toFixed(2);
  }).join(' ');
  const svg = svgPlot('Solid Fourier approximation and dashed ideal ' + name + ' from slightly below minus π to above π');
  graphGrid(svg);
  const reference = waveform === 0
    ? '0,48 25,48 25,192 310,192 310,48 595,48 595,192 620,192'
    : '0,107.37 25,120 167.5,192 452.5,48 595,120 620,132.63';
  polyline(svg, reference, 'reference');
  polyline(svg, points, 'trace');
  const legend = document.createElement('p');
  legend.className = 'plot-key';
  legend.textContent = 'Solid · approximation   /   Dashed · ideal ' + name;
  const peak = waveform === 0 ? wasm.sample(Math.PI / (2 * terms), terms, waveform) : wasm.sample(Math.PI / 2, terms, waveform);
  const rms = wasm.rms_error(terms, waveform).toFixed(5);
  plot.replaceChildren(svg, legend, labMetrics([
    ['Highest harmonic', String(2 * terms - 1)],
    ['RMS error per period', rms],
    [waveform === 0 ? 'First peak' : 'Peak at π/2', peak.toFixed(4)]
  ]));
  return terms + ' harmonics · ' + (waveform === 0 ? 'first peak ' : 'triangle wave · peak ') +
    peak.toFixed(4) + ' · RMS error ' + rms;
}
function runWireframe(wasm, values, plot) {
  const yaw = Number(values.yaw.value);
  const pitch = Number(values.pitch.value);
  const distance = Number(values.distance.value);
  const mode = Number(values.projection.value);
  const name = mode === 0 ? 'Perspective' : 'Orthographic';
  const svg = svgPlot(name + ' projection of a rotated cube. A larger marker identifies vertex 1.', '90 0 440 240');
  graphGrid(svg);
  const vertices = Array.from({length: 8}, (_, i) => {
    const x = 310 + 155 * wasm.project(i, 0, yaw, pitch, distance, mode);
    const y = 120 - 155 * wasm.project(i, 1, yaw, pitch, distance, mode);
    const depth = wasm.project(i, 2, yaw, pitch, distance, mode);
    return {x, y, depth};
  });
  for (const edge of [[0,1,2,3,0], [4,5,6,7,4], [0,4], [1,5], [2,6], [3,7]]) {
    polyline(svg, edge.map(i => vertices[i].x + ',' + vertices[i].y).join(' '), 'trace');
  }
  const v = vertices[0];
  svg.append(svgElement('circle', {cx:v.x, cy:v.y, r:4, class:'vertex-marker'}));
  const depths = vertices.map(vertex => vertex.depth);
  const xy = '(' + v.x.toFixed(1) + ', ' + v.y.toFixed(1) + ')';
  plot.replaceChildren(svg, labMetrics([
    ['Projection', name],
    ['Camera depth range', Math.min(...depths).toFixed(2) + '–' + Math.max(...depths).toFixed(2)],
    ['Vertex 1 on plot', xy]
  ]));
  return 'Yaw ' + yaw + '° · pitch ' + pitch + '° · camera distance ' + distance +
    ' · ' + name + ' · vertex 1 at ' + xy;
}
function runEntropy(wasm, values, plot) {
  const bytes = encoder.encode(values.text.value);
  writeInput(wasm, bytes);
  const entropy = wasm.analyze(bytes.length);
  if (!Number.isFinite(entropy)) throw new Error('Invalid sample');
  if (!bytes.length) {
    plot.replaceChildren();
    return 'Enter text to calculate a byte distribution.';
  }
  const frequencies = Array.from({length: 256}, (_, byte) => ({byte, count: wasm.count(byte)}))
    .filter(entry => entry.count > 0).sort((a, b) => b.count - a.count || a.byte - b.byte);
  const table = document.createElement('table');
  const caption = table.createCaption();
  caption.textContent = 'UTF-8 byte distribution';
  const head = table.createTHead().insertRow();
  for (const label of ['Byte', 'Frequency', 'Share']) {
    const cell = document.createElement('th');
    cell.scope = 'col';
    cell.textContent = label;
    head.append(cell);
  }
  const body = table.createTBody();
  for (const {byte, count} of frequencies) {
    const row = body.insertRow();
    const glyph = byte >= 33 && byte <= 126 ? ' (' + String.fromCharCode(byte) + ')' : '';
    const symbol = document.createElement('th');
    symbol.scope = 'row';
    symbol.textContent = '0x' + byte.toString(16).padStart(2, '0') + glyph;
    row.append(symbol);
    row.insertCell().textContent = String(count);
    const share = row.insertCell();
    const bar = document.createElement('progress');
    bar.max = bytes.length;
    bar.value = count;
    bar.setAttribute('aria-label', count + ' of ' + bytes.length + ' bytes');
    share.append(bar, ' ' + (100 * count / bytes.length).toFixed(1) + '%');
  }
  const distribution = document.createElement('div');
  distribution.className = 'distribution';
  distribution.tabIndex = 0;
  distribution.setAttribute('role', 'region');
  distribution.setAttribute('aria-label', 'Byte frequency table');
  distribution.append(table);
  plot.replaceChildren(labMetrics([
    ['Input size', bytes.length + ' B'],
    ['Shannon entropy', entropy.toFixed(4) + ' bits/B'],
    ['Ideal estimate¹', (bytes.length * entropy / 8).toFixed(2) + ' B']
  ]), distribution);
  const note = document.createElement('p');
  note.className = 'plot-key';
  note.textContent = '¹ From the measured byte frequencies, before metadata and whole-byte rounding.';
  plot.append(note);
  return bytes.length + ' bytes · ' + frequencies.length + ' unique · ' + entropy.toFixed(4) + ' bits per byte';
}
function runCompression(wasm, values, plot) {
  const bytes = encoder.encode(values.text.value);
  if (!bytes.length) {
    plot.replaceChildren();
    return 'Enter text to compare the two formats.';
  }
  writeInput(wasm, bytes);
  const results = ['Run pairs', 'Mixed blocks'].map((name, format) => {
    const start = performance.now();
    const count = wasm.compress(bytes.length, format);
    const elapsed = performance.now() - start;
    if (count < 0) throw new Error('Round-trip verification failed');
    const encoded = new Uint8Array(wasm.memory.buffer, wasm.output(), Math.min(count, 64));
    const hex = Array.from(encoded, value => value.toString(16).padStart(2, '0')).join(' ') + (count > 64 ? ' …' : '');
    return {name, count, elapsed, hex};
  });
  const table = document.createElement('table');
  table.createCaption().textContent = 'Encoded size · ' + bytes.length + ' input bytes';
  const head = table.createTHead().insertRow();
  for (const label of ['Format', 'Output', 'Share', 'Time']) {
    const cell = document.createElement('th');
    cell.scope = 'col';
    cell.textContent = label;
    head.append(cell);
  }
  const body = table.createTBody();
  const details = document.createElement('details');
  const summary = document.createElement('summary');
  summary.textContent = 'Inspect encoded bytes';
  details.append(summary);
  for (const {name, count, elapsed, hex} of results) {
    const row = body.insertRow();
    const label = document.createElement('th');
    label.scope = 'row';
    label.textContent = name;
    row.append(label);
    row.insertCell().textContent = count + ' B';
    row.insertCell().textContent = (100 * count / bytes.length).toFixed(1) + '%';
    row.insertCell().textContent = elapsed.toFixed(3) + ' ms';
    const listing = document.createElement('pre');
    listing.tabIndex = 0;
    listing.textContent = name + '\n' + hex;
    details.append(listing);
  }
  plot.replaceChildren(table, details);
  const [pairs, blocks] = results;
  return bytes.length + ' → ' + pairs.count + ' bytes · ' + (100 * pairs.count / bytes.length).toFixed(1) +
    '% of original with run pairs · ' + blocks.count + ' bytes with mixed blocks · both round trips verified';
}

const samples = {runs: 'A'.repeat(32) + 'B'.repeat(32), alternating: 'AB'.repeat(32), nepali: 'काठमाडौं नेपाल'};
const runs = {fourier: runFourier, wireframe: runWireframe, entropy: runEntropy, compression: runCompression};
for (const panel of document.querySelectorAll('[data-experiment]')) {
  const name = panel.dataset.experiment;
  const button = panel.querySelector('button');
  const fieldset = panel.querySelector('fieldset');
  const status = panel.querySelector('.lab-status');
  const plot = panel.querySelector('.plot');
  const values = Object.fromEntries(Array.from(fieldset.elements, field => [field.name, field]));
  let wasm;
  let frame;
  function update() {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      try {
        status.textContent = runs[name](wasm, values, plot);
        plot.hidden = !plot.childElementCount;
      } catch {
        status.textContent = 'The calculation failed. Try a smaller or different input.';
        plot.hidden = true;
      }
    });
  }
  button.addEventListener('click', async () => {
    button.disabled = true;
    status.textContent = 'Loading WebAssembly…';
    try {
      wasm = await loadModule(name);
      fieldset.disabled = false;
      update();
      button.textContent = 'Run again';
    } catch {
      status.textContent = 'WebAssembly could not load. Retry or use the explanation below.';
      button.textContent = 'Retry experiment';
    } finally {
      button.disabled = false;
    }
  });
  fieldset.addEventListener('input', event => {
    if (event.target === values.preset && values.preset.value) {
      values.text.value = samples[values.preset.value];
    } else if (event.target === values.text && values.preset) {
      values.preset.value = '';
    }
    update();
  });
}

const searchForm = document.querySelector('.search-form');
if (searchForm) {
  setupSearch(searchForm);
}
function safeField(value) {
  return value.normalize('NFC').toLowerCase().replace(/[\0\u001f]/g, ' ');
}
function highlighted(node, value, terms) {
  const escaped = terms.filter(Boolean).map(term => term.replace(/[.*+?^$\x7b\x7d()|[\]\\]/g, '\\$&'));
  if (!escaped.length) {node.textContent = value; return;}
  const pieces = value.split(new RegExp('(' + escaped.join('|') + ')', 'giu'));
  for (const [index, piece] of pieces.entries()) {
    if (index % 2) {
      const mark = document.createElement('mark');
      mark.textContent = piece;
      node.append(mark);
    } else node.append(piece);
  }
}
function resultCard(record, terms) {
  const row = document.createElement('article');
  row.className = 'index-row';
  const heading = document.createElement('h2');
  const link = document.createElement('a');
  const meta = document.createElement('div');
  const snippet = document.createElement('p');
  link.href = record.url;
  highlighted(link, record.title, terms);
  heading.append(link);
  meta.className = 'row-meta';
  meta.textContent = [record.kind, record.label, record.date].filter(Boolean).join(' / ');
  const text = record.text || '';
  const matchAt = terms.reduce((best, term) => {
    const match = text.toLowerCase().indexOf(term);
    return match < 0 ? best : Math.min(best, match);
  }, Infinity);
  const start = Math.max(0, matchAt - 42);
  const end = start + 185;
  const excerpt = !Number.isFinite(matchAt) || terms.some(term => record.summary.toLowerCase().includes(term))
    ? record.summary : (start ? '…' : '') + text.slice(start, end) + (end < text.length ? '…' : '');
  highlighted(snippet, excerpt, terms);
  row.append(meta, heading, snippet);
  return row;
}
async function setupSearch(form) {
  const status = document.querySelector('#search-status');
  const results = document.querySelector('#results');
  const fields = Object.fromEntries(Array.from(form.elements).filter(x => x.name).map(x => [x.name,x]));
  let data;
  let pending;
  let revision = 0;
  function applyUrl() {
    const params = new URLSearchParams(location.search);
    for (const [key, field] of Object.entries(fields)) field.value = params.get(key) || '';
  }
  function populate(select, items) {
    for (const item of [...new Set(items.filter(Boolean))].sort((a,b) => a.localeCompare(b))) {
      select.add(new Option(item,item));
    }
  }
  function loadIndex() {
    pending ??= Promise.all([
      loadModule('search'),
      fetch('/search-index.json?v=' + release).then(response => {
        if (!response.ok) throw new Error('Search index request failed');
        return response.json();
      })
    ]).then(([wasm, records]) => {
      const query = new Uint8Array(wasm.memory.buffer, wasm.query_ptr(), 1024);
      const input = new Uint8Array(wasm.memory.buffer, wasm.record_ptr(), 65536);
      const indexed = records.map(record => ({
        record,
        bytes: encoder.encode([
          safeField(record.kind), record.topics.map(safeField).join('\u001f'),
          [record.label, record.category].map(safeField).join('\u001f'),
          ...[record.title,record.summary,record.keywords,record.text].map(safeField)
        ].join('\0'))
      }));
      populate(fields.topic, records.flatMap(record => record.topics));
      populate(fields.label, records.flatMap(record => [record.label, record.category]));
      const params = new URLSearchParams(location.search);
      for (const key of ['topic','label']) fields[key].value = params.get(key) || '';
      data = {wasm, query, input, indexed};
    }).catch(error => {pending = undefined; throw error;});
    return pending;
  }
  async function update() {
    const run = ++revision;
    status.textContent = 'Searching…';
    try {
      if (!data) await loadIndex();
      if (run !== revision) return;
      const {wasm, query, input, indexed} = data;
      const terms = safeField(fields.q.value.slice(0, 160)).trim().split(/\s+/).filter(Boolean).slice(0, 32);
      const payload = encoder.encode([terms.join(' '),fields.kind.value,fields.topic.value,fields.label.value].map(safeField).join('\0'));
      if (payload.length > query.length) throw new Error('Search query is too large');
      query.set(payload);
      const matches = [];
      for (const {record, bytes} of indexed) {
        if (bytes.length > input.length) continue;
        input.set(bytes);
        const score = wasm.rank(payload.length, bytes.length);
        if (score >= 0) matches.push({record,score});
      }
      const byDate = (a,b) => b.record.date.localeCompare(a.record.date);
      matches.sort((a,b) => (fields.sort.value === 'date' ? byDate(a,b) : b.score - a.score) ||
        (fields.sort.value === 'date' ? b.score - a.score : byDate(a,b)) || a.record.title.localeCompare(b.record.title));
      results.replaceChildren(...matches.map(({record}) => resultCard(record, terms)));
      status.textContent = matches.length ? matches.length + (matches.length === 1 ? ' result' : ' results') : 'No matching records.';
    } catch {
      if (run !== revision) return;
      status.textContent = 'Search could not load. Submit again or browse the topic directory.';
      const topics = document.createElement('a');
      topics.href = '/topics/';
      topics.textContent = 'Browse topics';
      results.replaceChildren(topics);
    }
  }
  function submit() {
    const params = new URLSearchParams();
    for (const [key, field] of Object.entries(fields)) if (field.value) params.set(key, field.value);
    const query = params.toString();
    const url = location.pathname + (query ? '?' + query : '');
    if (location.pathname + location.search !== url) history.pushState(null, '', url);
    update();
  }
  form.addEventListener('submit', event => {event.preventDefault(); submit();});
  form.querySelector('.filters').addEventListener('change', submit);
  window.addEventListener('popstate', () => {applyUrl(); update();});
  applyUrl();
  update();
}
