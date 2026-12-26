{
const $ = i => document.getElementById(i), esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
$('bars').innerHTML = [['Families with food for more than half a year', 66, '66%'], ['Time an ordinary one of those families has left over', 48, '48%'], ['Food that rots, against what everybody needs', 92, '92%'], ['Families that go hungry all the same', 4.8, '4.8%'], ['Families that live from a craft', .1, '0.1%']]
  .map(([t, w, v]) => `<div class="bar"><span>${t}</span><span class="v"><i style="width:${w * .8}%"></i>${v}</span></div>`).join('');

// ---- the engine: one worker for each world ----
const unpack = async () => {
  const z = Uint8Array.from(atob(self.ENGINE), c => c.charCodeAt(0));
  return new Uint8Array(await new Response(new Blob([z]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
};
let bytes;
const engine = async () => {
  bytes ??= await unpack();
  try {
    const url = URL.createObjectURL(new Blob([`self.runWorld=${self.runWorld};(${workerMain})()`], { type: 'text/javascript' }));
    const w = new Worker(url), wait = new Map(); let n = 0;
    const ask = (ask, m = {}, extra) => new Promise((ok, no) => { wait.set(++n, [ok, no]); w.postMessage({ id: n, ask, ...m }, extra || []); });
    w.onmessage = ({ data }) => { const [ok, no] = wait.get(data.id); wait.delete(data.id); data.error ? no(Error(data.error)) : ok(data); };
    w.onerror = x => { for (const [, no] of wait.values()) no(Error(x.message || 'worker')); wait.clear(); };
    await Promise.race([ask('', { engine: bytes }), new Promise((_, no) => setTimeout(() => no(Error('slow')), 15000))]);
    return { ask, stop: () => w.terminate() };
  } catch { // no workers here: the same engine in the page itself
    const w = await self.runWorld(bytes);
    return { ask: async (a, m = {}) => { await new Promise(r => setTimeout(r)); return w[a](m); }, stop() {} };
  }
};
function workerMain() {
  let world, line = Promise.resolve();
  self.onmessage = ({ data: m }) => { line = line.then(async () => {
    try { if (m.engine) { world = await self.runWorld(m.engine); return postMessage({ id: m.id }); } postMessage({ id: m.id, ...world[m.ask](m) }); }
    catch (x) { postMessage({ id: m.id, error: String(x) }); }
  }); };
}

// ---- what the page knows ----
// g.a: the world with you. g.b: without you, from the first visit on. A new kind of deed needs one more question to the engine and one more button.
let g = null, turn = 0;
const quiet = matchMedia('(prefers-reduced-motion: reduce)').matches;
let playing = !quiet, fast = 1, sel = null, info = null, pack = null, without = false, news = [], busy = false;
const view = () => without && g.b ? g.b.s : g.a.s;
const year = () => Math.floor(g.a.s.now / 4);
const plain = s => { s = s.replace(/^\((.*)\)$/, '$1').replace(/\brod\b/g, 'stick').replace(/\bvessel\b/g, 'container').replace(/\blump\b/g, 'block').replace(/ set in /g, ' fixed in ').replace(/mixed earth #\d+/g, 'mixed earth'); return s; };
const hint = t => { $('hint').textContent = t; };

const begin = async seed => {
  const t = ++turn; if (g) { g.a.w.stop(); g.b?.w.stop(); }
  g = null; sel = info = pack = null; without = false; news = []; side();
  hint('A new land is made.');
  const w = await engine(); if (t !== turn) return w.stop();
  const s = await w.ask('start', { seed, size: 12 }); if (t !== turn) return w.stop();
  g = { seed, land: s.land, a: { w, s }, b: null, deeds: [], most: 0 };
  paint(); fit(); draw(); side(); tick(t);
  hint(playing ? 'About 160 people, and all they can do is gather food. Tap a red hut to visit a family.' : 'About 160 people, and all they can do is gather food. Press Go on, or tap a red hut to visit a family.');
};
const tick = async t => {
  while (t === turn && g) {
    if (!playing || busy) { await new Promise(r => setTimeout(r, 60)); continue; }
    const t0 = performance.now(); busy = true;
    try {
      const n = fast ? (g.a.s.people < 500 ? 2 : 1) : 1;
      const [a, b] = await Promise.all([g.a.w.ask('years', { n }), g.b?.w.ask('years', { n })]);
      if (t !== turn) return;
      g.a.s = a; if (g.b) g.b.s = b;
      for (const x of a.news) news.unshift(x); news.length = Math.min(news.length, 60);
      if (sel && !(without && g.b)) info = (await g.a.w.ask('home', { who: sel })).home;
      else if (sel) info = (await g.b.w.ask('home', { who: sel })).home;
    } catch (x) { playing = false; hint('The engine stopped: ' + x.message); } finally { busy = false; }
    if (t !== turn) return;
    draw(); if (!$('side').matches(':hover,:focus-within') || !sel) side();
    await new Promise(r => setTimeout(r, Math.max(quiet ? 200 : 0, (fast ? 90 : 700) - (performance.now() - t0))));
  }
};
const alone = async f => { while (busy) await new Promise(r => setTimeout(r, 15)); busy = true; try { return await f(); } finally { busy = false; } };
const visit = async id => { sel = id; const t = turn; await alone(async () => { info = (await (without && g.b ? g.b : g.a).w.ask('home', { who: id })).home; }); if (t === turn) { draw(); side(); } };

const learn = async way => {
  const k = info.knows.find(x => x[0] === way); if (!k) return;
  g.most = 0; pack = { from: sel, way, what: plain(k[1]), who: info.name };
  await alone(async () => { const r = await g.a.w.ask('follow', { home: sel, way }); if (r.ok) g.a.s = { ...r, news: [] }; if (g.b) await g.b.w.ask('follow', { home: sel, way }).then(r => { g.b.s = { ...r, news: [] }; }); });
  const n = g.a.s.homes.filter(h => h[7]).length;
  hint(`You learned it: ${pack.what}. ${n === 1 ? 'Only this family knows it' : n + ' families know it, in purple'}. Now tap a red hut and show it there.`);
  draw(); side();
};
const show = async () => {
  const to = sel, name = info.name;
  await alone(async () => {
    if (!g.b) { // from here on there are two histories
      const { world } = await g.a.w.ask('save'), w = await engine();
      const s = await w.ask('load', { world }, [world]); g.b = { w, s };
      const r = await w.ask('follow', { home: pack.from, way: pack.way }); g.b.s = { ...r, news: [] };
    }
    const r = await g.a.w.ask('carry', { from: pack.from, way: pack.way, to });
    if (r.ok) { g.a.s = { ...r, news: [] }; g.deeds.push({ y: year(), what: pack.what, to: name }); hint(`${name} watched you closely. The world is split now: in one you came by, in the other you never did.`); }
    else hint(`Nothing new for them: ${name} can do this already, or whoever showed you is gone.`);
    info = (await g.a.w.ask('home', { who: to })).home;
  });
  draw(); side();
};

// ---- beside the map ----
const side = () => {
  if (!g) { $('side').innerHTML = '<h3>One moment</h3>'; return; }
  const S = view(), know = s => s.homes.filter(h => h[7]).length; let h = '';
  $('yr').textContent = 'Year ' + year(); $('ppl').textContent = `${S.people.toLocaleString('en')} people, ${S.homes.length.toLocaleString('en')} families`;
  if (g.b) {
    const d = g.deeds.at(-1), A = g.a.s, B = g.b.s; g.most = Math.max(g.most, know(A));
    h += `<h3>What your visit changed</h3><div class="two"><span></span><span class="y">with you</span><span class="n">without</span>
      <span>Families who can do it</span><b class="y">${know(A)}</b><b class="n">${know(B)}</b><span>People</span><b class="y">${A.people}</b><b class="n">${B.people}</b><span>Kinds of things in use</span><b class="y">${A.kinds}</b><b class="n">${B.kinds}</b></div>
      <p class="s">${d ? `Year ${d.y}: you showed ${esc(d.to)} this: ${esc(d.what)}.` : ''}${know(A) ? '' : ` At most ${g.most} families knew it, then it was forgotten.`} A skill can be followed from hand to hand. People and kinds also drift apart by chance.</p>
      <div class="row"><button id="with" aria-pressed="${!without}">See with you</button><button id="wout" aria-pressed="${without}">Without you</button></div>`;
  }
  if (pack) h += `<h3>In your head</h3><p>${esc(pack.what)}, learned from ${esc(pack.who)}.</p>`;
  if (sel && !info) h += '<h3>This hut stands empty</h3><p>The last of them died or moved in with others.</p>';
  if (sel && info) {
    const f = info, me = S.homes.find(x => x[0] === sel);
    h += `<h3>The family of ${esc(f.name)}</h3><p class="s">${f.who.map(p => `${esc(p[0])}, ${p[1]}`).join(' · ')}</p>`;
    if (pack && sel !== pack.from && !without) h += me?.[7] ? '<p><b>They can do what you carry already.</b></p>' : `<p><button class="go" id="show">Show them</button></p>`;
    h += `<p>${f.fed < .9 ? '<b>They are hungry.</b>' : 'They have enough to eat'} and food for ${f.store < 1 ? 'a few weeks' : Math.round(f.store) + ' months'}. ${me ? (me[6] > 30 ? 'Others here think well of them.' : me[6] < -30 ? 'Others here are angry with them.' : '') : ''}</p>`;
    if (f.groups.some(x => x[2].length)) h += '<h3>They have agreed</h3>' + f.groups.filter(x => x[2].length).map(x => `<p class="quote">“${esc(x[2][0])}”</p><p class="s">The ${esc(x[0])}, ${x[1]} people</p>`).join('');
    if (f.words.length) h += '<h3>Words they made for themselves</h3><ul>' + f.words.map(x => `<li>What is <b>${esc(x[0])}</b> is good for ${esc(x[1])}</li>`).join('') + '</ul>';
    if (f.ties.length) h += '<h3>Others in their minds</h3><ul>' + f.ties.map(x => `<li>${x[1] > 0 ? 'Grateful to' : 'Disappointed in'} ${esc(x[0])}</li>`).join('') + '</ul>';
    if (!without) h += '<h3>Learn something from them</h3>' + f.knows.slice(0, 14).map(k => `<button class="pick" data-way="${k[0]}">${esc(plain(k[1]))}<span>${esc(k[2])}. <b>${k[6] === 1 ? 'Nobody else knows it' : k[6] + ' families know it'}.</b> ${k[4] ? `From ${esc(k[4])}` : 'They found it out themselves'}, ${k[5]} years ago</span></button>`).join('');
  } else h += `<h3>What they came up with</h3>${news.length ? '<ul>' + news.map(x => `<li><b>${x[0]}</b> ${esc(plain(x[2]).replace(/[()]/g, ''))}</li>`).join('') + '</ul>' : '<p class="s">Nothing yet that ten families do. It takes some decades.</p>'}`;
  const el = $('side'), y = el.scrollTop; el.innerHTML = h; el.scrollTop = y;
};
$('side').onclick = e => {
  const b = e.target.closest('button'); if (!b) return;
  if (b.dataset.way) learn(+b.dataset.way); else if (b.id === 'show') { b.disabled = true; show(); }
  else if (b.id === 'with' || b.id === 'wout') { without = b.id === 'wout'; if (sel) visit(sel); draw(); side(); }
};

// ---- the map ----
const c = $('c'), x = c.getContext('2d'), CELL = 72;
let relief, cam = { x: 0, y: 0, k: 1 }, spots = [];
const hash = (a, b = 0) => { let v = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35); v ^= v >>> 15; v = Math.imul(v, 0x2c1b3c6d); v ^= v >>> 13; return (v >>> 0) / 2 ** 32; };
const noise = (u, v) => { const a = Math.floor(u), b = Math.floor(v), f = u - a, h = v - b, s = f * f * (3 - 2 * f), t = h * h * (3 - 2 * h); return (hash(a, b) * (1 - s) + hash(a + 1, b) * s) * (1 - t) + (hash(a, b + 1) * (1 - s) + hash(a + 1, b + 1) * s) * t; };
const rough = (u, v) => .5 * noise(u, v) + .3 * noise(u * 2.3 + 9, v * 2.3) + .2 * noise(u * 5.1, v * 5.1 + 7);
const paint = () => { // a shaded relief as in an old Swiss atlas, light from the north-west
  const { w, h, sq } = g.land, W = w * CELL, H = h * CELL, sd = g.seed % 997;
  relief = Object.assign(document.createElement('canvas'), { width: W, height: H });
  const r = relief.getContext('2d'), im = r.createImageData(W, H), D = im.data, top = Math.max(200, ...sq.map(s => s[1]));
  const at = (u, v, i) => { u = Math.min(w - 1, Math.max(0, u)); v = Math.min(h - 1, Math.max(0, v)); const a = Math.floor(u), b = Math.floor(v), a2 = Math.min(w - 1, a + 1), b2 = Math.min(h - 1, b + 1), f = u - a, k = v - b, q = (m, n) => sq[n * w + m][i]; return (q(a, b) * (1 - f) + q(a2, b) * f) * (1 - k) + (q(a, b2) * (1 - f) + q(a2, b2) * f) * k; };
  const HT = new Float32Array(W * H), shore = new Float32Array(W * H);
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
    const u = i / CELL - .5, v = j / CELL - .5, n = rough(i / 40 + sd, j / 40);
    const l = at(u, v, 0) + (n - .5) * .5; shore[j * W + i] = l;
    HT[j * W + i] = l < .5 ? 0 : at(u, v, 1) / top + (n - .5) * (.25 + .5 * at(u, v, 1) / top);
  }
  const mix = (a, b, t) => a.map((z, i) => z + (b[i] - z) * Math.max(0, Math.min(1, t)));
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) {
    const p = j * W + i, l = shore[p]; let col;
    if (l < .5) col = mix([196, 224, 230], [118, 171, 194], (.5 - l) * 3.2);
    else {
      const u = i / CELL - .5, v = j / CELL - .5, H0 = HT[p], open = at(u, v, 5), rain = at(u, v, 3);
      col = mix(mix([150, 186, 128], [214, 212, 150], open * 1.1 - rain / 3000), [205, 178, 138], H0 * 1.1 - .35); col = mix(col, [240, 238, 232], H0 * 2 - 1.7);
      const dx = HT[Math.min(p + 2, W * H - 1)] - HT[Math.max(p - 2, 0)], dy = HT[Math.min(p + 2 * W, W * H - 1)] - HT[Math.max(p - 2 * W, 0)], s = Math.max(-1, Math.min(1, (dx + dy) * 7));
      col = s > 0 ? mix(col, [84, 104, 132], s * .55) : mix(col, [255, 252, 228], -s * .6);
      if (l < .515) col = [116, 150, 150];
    }
    D[p * 4] = col[0]; D[p * 4 + 1] = col[1]; D[p * 4 + 2] = col[2]; D[p * 4 + 3] = 255;
  }
  r.putImageData(im, 0, 0);
  r.lineCap = r.lineJoin = 'round'; // rivers run to the lowest square beside them
  const flow = sq.filter(s => s[0]).map(s => s[4]).sort((a, b) => b - a), least = Math.max(1, flow[flow.length * .38 | 0] || 1), wet = Object.assign(document.createElement('canvas'), { width: W, height: H }), top2 = r;
  { const r = wet.getContext('2d'); r.lineCap = r.lineJoin = 'round';
  sq.forEach((s, i) => { if (!s[0] || s[4] < least) return; const a = i % w, b = i / w | 0; let best = null;
    for (const [m, n] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, 1], [1, -1], [-1, -1]]) { const u = a + m, v = b + n; if (u < 0 || v < 0 || u >= w || v >= h) continue; const t = sq[v * w + u], z = t[0] ? t[1] : -1; if (z < s[1] && (!best || z < best[2])) best = [u, v, z]; }
    if (!best) return; const [x0, y0, x1, y1] = [...river(a, b), ...river(best[0], best[1])], e = hash(i, 5) - .5;
    r.strokeStyle = '#5f9dbd'; r.lineWidth = Math.min(7, 1.2 + Math.log2(1 + s[4]) * .7); r.beginPath(); r.moveTo(x0, y0); r.quadraticCurveTo((x0 + x1) / 2 + e * 40, (y0 + y1) / 2 - e * 40, x1, y1); r.stroke(); });
  const m = r.getImageData(0, 0, W, H); for (let p = 0; p < W * H; p++) if (shore[p] < .5) m.data[p * 4 + 3] = 0; r.putImageData(m, 0, 0); }
  top2.drawImage(wet, 0, 0);

};
const river = (a, b) => [(a + .3 + .4 * hash(a, b + 50)) * CELL, (b + .3 + .4 * hash(b, a + 90)) * CELL];
const spot = (id, sq) => { const a = sq % g.land.w, b = sq / g.land.w | 0, k = id % 2 ** 31, v = Math.floor(k / 7) % 5, [rx, ry] = river(a, b); // homes gather in a few hamlets of a square, near its water
  const m = [rx + (hash(sq, v) - .5) * CELL * .62, ry + (hash(sq, v + 20) - .5) * CELL * .62], an = hash(k, 1) * 6.283, d = Math.sqrt(hash(k, 2)) * 13;
  return [Math.max(a * CELL + 5, Math.min((a + 1) * CELL - 5, m[0] + Math.cos(an) * d)), Math.max(b * CELL + 5, Math.min((b + 1) * CELL - 5, m[1] + Math.sin(an) * d))]; };
const size = () => { const r = c.getBoundingClientRect(), d = Math.min(2, devicePixelRatio || 1); c.width = r.width * d; c.height = r.height * d; return [r.width, r.height, d]; };
const fit = () => { const r = c.getBoundingClientRect(), W = g.land.w * CELL, H = g.land.h * CELL, k = Math.max(r.width / W, r.height / H); cam = { k, x: (r.width - W * k) / 2, y: (r.height - H * k) / 2 }; };
const hold = () => { const r = c.getBoundingClientRect(), W = g.land.w * CELL * cam.k, H = g.land.h * CELL * cam.k; cam.x = W < r.width ? (r.width - W) / 2 : Math.min(0, Math.max(r.width - W, cam.x)); cam.y = H < r.height ? (r.height - H) / 2 : Math.min(0, Math.max(r.height - H, cam.y)); };
const draw = () => {
  if (!g || !relief) return; const [W, H, d] = size(), S = view(), k = cam.k; hold();
  const dark = matchMedia('(prefers-color-scheme: dark)').matches && document.documentElement.dataset.theme !== 'light' || document.documentElement.dataset.theme === 'dark';
  x.setTransform(d, 0, 0, d, 0, 0); x.clearRect(0, 0, W, H); x.imageSmoothingQuality = 'high'; x.drawImage(relief, cam.x, cam.y, relief.width * k, relief.height * k);
  if (dark) { x.fillStyle = 'rgba(10,28,48,.42)'; x.fillRect(0, 0, W, H); }
  spots = S.homes.map(h => { const [a, b] = spot(h[0], h[1]); return { h, x: cam.x + a * k, y: cam.y + b * k }; });
  const by = new Map(spots.map(s => [s.h[0], s])), u = Math.max(3.2, Math.min(11, 3.3 * k));
  for (const s of spots) if (s.h[3] > .05) { const n = Math.sqrt(Math.min(s.h[3], 6)) * u * 1.25, a = hash(s.h[0] % 2 ** 31, 3) * 3; x.save(); x.translate(s.x + Math.cos(a) * u * 2.2, s.y + Math.sin(a) * u * 2.2); x.rotate(a); x.fillStyle = '#e3bd4f'; x.fillRect(-n / 2, -n / 2, n, n); x.strokeStyle = '#a9802a'; x.lineWidth = .7; x.beginPath(); for (let i = 1; i < 4; i++) { x.moveTo(-n / 2, -n / 2 + n * i / 4); x.lineTo(n / 2, -n / 2 + n * i / 4); } x.stroke(); x.restore(); }
  if (k > 1.3) { x.fillStyle = '#fdfbf2'; for (const s of spots) for (let i = 0; i < Math.min(5, s.h[4] / 8); i++) { x.beginPath(); x.ellipse(s.x + (hash(s.h[0] % 2 ** 31, i + 9) - .5) * u * 9, s.y + (hash(s.h[0] % 2 ** 31, i + 19) - .5) * u * 9, u * .42, u * .28, 0, 0, 7); x.fill(); } }
  x.strokeStyle = 'rgba(106,63,160,.55)'; x.lineWidth = 1.4; x.beginPath(); // who had it from whom
  if (pack) for (const s of spots) if (s.h[7] && s.h[8]) { const f = by.get(s.h[8]); if (f) { x.moveTo(f.x, f.y); x.quadraticCurveTo((f.x + s.x) / 2, (f.y + s.y) / 2 - Math.hypot(f.x - s.x, f.y - s.y) * .22, s.x, s.y); } } x.stroke();
  for (const s of spots) { const q = pack && s.h[7], n = u * (.8 + Math.min(.5, s.h[2] / 14)); // a hut: shadow, wall, roof
    x.fillStyle = 'rgba(30,40,60,.32)'; x.beginPath(); x.moveTo(s.x - n, s.y + n); x.lineTo(s.x + n, s.y + n); x.lineTo(s.x + n * 2.2, s.y + n * .3); x.lineTo(s.x + n * .7, s.y - n * .3); x.fill();
    x.fillStyle = '#fff6e8'; x.fillRect(s.x - n * .8, s.y - n * .1, n * 1.6, n * 1.1); x.fillStyle = q ? '#6a3fa0' : s.h[5] ? '#6d625c' : '#d3301c'; x.beginPath(); x.moveTo(s.x - n * 1.15, s.y); x.lineTo(s.x, s.y - n * 1.2); x.lineTo(s.x + n * 1.15, s.y); x.fill(); }
  const me = by.get(sel); if (me) { x.strokeStyle = '#fff'; x.lineWidth = 5; x.beginPath(); x.arc(me.x, me.y, u * 2.6 + 4, 0, 7); x.stroke(); x.strokeStyle = '#14252b'; x.lineWidth = 2.2; x.stroke(); }
};
const zoom = (f, px, py) => { const r = c.getBoundingClientRect(); px ??= r.width / 2; py ??= r.height / 2; const k = Math.max(.4, Math.min(7, cam.k * f)); cam.x = px - (px - cam.x) * k / cam.k; cam.y = py - (py - cam.y) * k / cam.k; cam.k = k; draw(); };
const fingers = new Map(); let moved = 0;
c.onpointerdown = e => { fingers.set(e.pointerId, e); moved = 0; try { c.setPointerCapture(e.pointerId); } catch {} };
c.onpointermove = e => { const o = fingers.get(e.pointerId); if (!o || !g) return; const r = c.getBoundingClientRect();
  if (fingers.size === 2) { const z = [...fingers.values()].find(f => f !== o), a = Math.hypot(o.clientX - z.clientX, o.clientY - z.clientY), b = Math.hypot(e.clientX - z.clientX, e.clientY - z.clientY); if (a > 9) zoom(b / a, (e.clientX + z.clientX) / 2 - r.left, (e.clientY + z.clientY) / 2 - r.top); moved = 99; }
  else { cam.x += e.clientX - o.clientX; cam.y += e.clientY - o.clientY; moved += Math.abs(e.clientX - o.clientX) + Math.abs(e.clientY - o.clientY); if (moved > 5) draw(); } fingers.set(e.pointerId, e); };
c.onpointerup = c.onpointercancel = e => { fingers.delete(e.pointerId); if (e.type !== 'pointerup' || moved > 8 || !g) return; const r = c.getBoundingClientRect(), a = e.clientX - r.left, b = e.clientY - r.top; let best = null, bd = 26; for (const s of spots) { const q = Math.hypot(s.x - a, s.y - b); if (q < bd) { bd = q; best = s; } } if (best) visit(best.h[0]); else { sel = info = null; draw(); side(); } };
c.addEventListener('wheel', e => { if (!g || !(e.ctrlKey || e.metaKey || document.fullscreenElement) && Math.abs(e.deltaY) < 1) return; e.preventDefault(); const r = c.getBoundingClientRect(); zoom(Math.exp(-e.deltaY * .0015), e.clientX - r.left, e.clientY - r.top); }, { passive: false });
$('in').onclick = () => g && zoom(1.5); $('outb').onclick = () => g && zoom(1 / 1.5);
const label = () => { $('play').textContent = playing ? 'Pause' : 'Go on'; $('speed').textContent = fast ? 'Fast' : 'Slow'; };
$('play').onclick = () => { playing = !playing; label(); }; $('speed').onclick = () => { fast = 1 - fast; label(); };
$('fresh').onclick = () => begin(10000 + Math.floor(Math.random() * 90000));
const ro = new ResizeObserver(() => { if (g) draw(); }); ro.observe(c);
new MutationObserver(draw).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
document.addEventListener('visibilitychange', () => { if (document.hidden && playing) { playing = false; label(); } });
label(); begin(20261).catch(e => hint('This browser could not start the engine: ' + e.message));
}
