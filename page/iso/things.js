// Draws any thing from the way it is put together. There is no picture of a mill or a cart in here:
// only twelve forms, five ways to join parts, and how materials look.
// A thing nobody has made yet is drawn the same way as every other one.
const drawThing = (() => {
const T = THREE;
const LOOK = {
  // minerals and metals: a new mixture gets the colour of what is in it
  copper: '#c87845', tin: '#c9ced2', iron: '#6d757c', 'iron carbide': '#4d5359', lead: '#5e6470', silver: '#e2e6e8', gold: '#e8b93a', zinc: '#a9b3b8', carbon: '#29292b', sulphur: '#e3d03e', silicon: '#5b6673', aluminium: '#d5dadd',
  quartz: '#d3cdbf', calcite: '#e8e2d2', kaolinite: '#dac7ab', 'burnt kaolinite': '#cc7f55', mullite: '#d8b48c', anorthite: '#8f8d8a', alumina: '#c9b79d', 'potash silicate': '#d9b9a8', 'soda silicate': '#bcd8cf', 'lime silicate': '#c8d2c4', 'soda glass': '#a5d6cb', 'iron slag': '#3c3a3a',
  'red iron oxide': '#9c4329', goethite: '#a9762f', magnetite: '#35363a', wuestite: '#3b3b3d', malachite: '#2f8f6a', 'red copper oxide': '#a23c2c', 'black copper oxide': '#33302f', chalcopyrite: '#b79a45', pyrite: '#c5ad58', 'tin oxide': '#5a463a', galena: '#555b66', 'zinc oxide': '#e9e7de', gypsum: '#eeeae0', salt: '#f3f3f0',
  // living stuff
  bark: '#7e5b3c', 'soft wood': '#cba36c', 'hard wood': '#94633a', 'green branch': '#8a9a55', 'bast fibre': '#d6c598', 'flax fibre': '#e0d8b2', wool: '#efe8d8', leather: '#8c5733', hide: '#a27c58', bone: '#ece3cb', horn: '#6f5b46', antler: '#d9c7a2', reed: '#b9b25f', straw: '#dcc56f',
};
// what is known of any other material is at least its kind
const KIND = { Rock: '#9a948a', Earth: '#a5713f', Metal: '#9ba3a8', Fired: '#c4693f', Glass: '#9fcfc4', Living: '#b08a5a', Food: '#d8b458', Char: '#2c2b2a', Water: '#5aa6b8' };
const colourOf = r => {
  const c = new T.Color(0, 0, 0), known = (r.mix || []).filter(m => LOOK[m[0]]), sum = known.reduce((a, m) => a + m[1], 0);
  if (LOOK[r.of]) c.set(LOOK[r.of]);
  else if (r.is !== 'Fired' && sum > .5) { const t = new T.Color(); for (const [n, s] of known) { t.set(LOOK[n]); c.r += t.r * s / sum; c.g += t.g * s / sum; c.b += t.b * s / sum } }
  else { c.set(KIND[r.is] || '#999999'); let h = 0; for (const x of r.of) h = (h * 31 + x.charCodeAt(0)) >>> 0; c.offsetHSL(((h % 17) / 17 - .5) * .05, 0, ((h >> 5) % 13 / 13 - .5) * .12) }
  if (r.is === 'Metal') c.offsetHSL(0, 0, .05 * (r.shine || 0));
  return c;
};
const tint = (g, c) => {
  g = g.index ? g.toNonIndexed() : g; const n = g.attributes.position.count, a = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) a.set([c.r, c.g, c.b], i * 3);
  const o = new T.BufferGeometry(); o.setAttribute('position', g.attributes.position); o.setAttribute('normal', g.attributes.normal); o.setAttribute('color', new T.BufferAttribute(a, 3)); return o;
};
const join = gs => {
  const o = new T.BufferGeometry();
  for (const k of ['position', 'normal', 'color']) { const n = gs.reduce((a, g) => a + g.attributes[k].array.length, 0), a = new Float32Array(n); let i = 0; for (const g of gs) { a.set(g.attributes[k].array, i); i += g.attributes[k].array.length } o.setAttribute(k, new T.BufferAttribute(a, 3)) }
  return o;
};
const box = g => { g.computeBoundingBox(); const b = g.boundingBox, s = b.getSize(new T.Vector3()), c = b.getCenter(new T.Vector3()); return { b, s, c, most: Math.max(s.x, s.y, s.z) } };
const put = (g, x, y, z, rx = 0, ry = 0, rz = 0) => { const o = g.clone(); o.applyMatrix4(new T.Matrix4().compose(new T.Vector3(x, y, z), new T.Quaternion().setFromEuler(new T.Euler(rx, ry, rz)), new T.Vector3(1, 1, 1))); return o };
const floor = g => { const b = box(g); return put(g, -b.c.x, -b.b.min.y, -b.c.z) };
const grow = (g, k) => { const o = g.clone(); o.scale(k, k, k); return o };
// a part that would be too small to see is drawn larger: at least a third of the other
const seen = (ga, gb) => { const a = box(ga).most, b = box(gb).most; return a < b * .3 ? [grow(ga, b * .3 / a), gb] : b < a * .3 ? [ga, grow(gb, a * .3 / b)] : [ga, gb] };
const tube = (pts, r, n = 14) => new T.TubeGeometry(new T.CatmullRomCurve3(pts.map(p => new T.Vector3(...p))), n, r, 5);

// ---- a single piece of stuff, in metres, standing on the ground
const FORMS = {
  Rod: (L, W, V, r) => { const d = Math.max(Math.sqrt(4 * V / Math.PI / L), L / 34) / 2, tip = r.sharp ? L * .1 : 0, a = new T.CylinderGeometry(d, d, L - tip, 7).translate(0, (L - tip) / 2, 0); return tip ? [a, new T.ConeGeometry(d, tip, 7).translate(0, L - tip / 2, 0)] : [a] },
  Lump: (L) => [new T.IcosahedronGeometry(L / 2, 1).scale(1, .8, .92).translate(0, L * .4, 0)],
  Flake: (L) => { const s = new T.Shape([[-.3, 0], [.3, 0], [.26, .6], [0, 1], [-.26, .6]].map(p => new T.Vector2(p[0] * L, p[1] * L))); return [new T.ExtrudeGeometry(s, { depth: L * .05, bevelEnabled: true, bevelSize: L * .04, bevelThickness: L * .04, bevelSegments: 1 }).translate(0, 0, -L * .025)] },
  Sheet: (L, W) => [new T.BoxGeometry(W, L, Math.max(.008, L * .025)).translate(0, L / 2, 0)],
  Cloth: (L, W) => [new T.BoxGeometry(W, L, Math.max(.006, L * .015)).translate(0, L / 2, 0)],
  Net: (L) => { const o = [], t = L * .012; for (let i = 0; i <= 6; i++) o.push(new T.BoxGeometry(t, L, t).translate((i / 6 - .5) * L, L / 2, 0), new T.BoxGeometry(L, t, t).translate(0, i / 6 * L, 0)); return o },
  Cord: (L, W) => { const R = Math.min(.12, Math.max(.05, L / 40)), t = Math.max(W / 2, R * .09); return [0, 1, 2].map(i => new T.TorusGeometry(R * (1 - i * .08), t, 5, 18).rotateX(Math.PI / 2).translate(0, t + i * t * 1.6, 0)) },
  Vessel: (L) => [new T.LatheGeometry([[0, 0], [.27, 0], [.46, .2], [.5, .42], [.42, .68], [.36, .76], [.42, .82], [.36, .8], [.3, .74], [.42, .42], [.2, .06], [0, .05]].map(p => new T.Vector2(p[0] * L, p[1] * L)), 18)],
  Disc: (L, W, V) => { const t = Math.max(V / (.785 * L * L), L * .06); return [new T.CylinderGeometry(L / 2, L / 2, t, 22).translate(0, t / 2, 0)] },
  Block: (L, W) => [new T.BoxGeometry(L, W, W).translate(0, W / 2, 0)],
  Hollow: (L, W) => { const w = W || L; return [new T.BoxGeometry(L, w * .7, w).translate(0, w * .35, 0), new T.BoxGeometry(L * .7, w * .06, w * .6).translate(0, w * .72, 0)] },
  Tube: (L) => { const d = L / 14; return [new T.LatheGeometry([[d, 0], [d, L], [d * .7, L], [d * .7, 0], [d, 0]].map(p => new T.Vector2(...p)), 10)] },
  Bulk: () => [new T.ConeGeometry(.2, .18, 9).translate(0, .09, 0)],
};
const single = r => { const L = Math.max(.03, r.long || .1), W = Math.max(.01, r.wide || L / 2), c = colourOf(r); const parts = (FORMS[r.f] || FORMS.Lump)(L, W, (r.litres || .1) / 1000, r); return join(parts.map((g, i) => tint(g, r.f === 'Hollow' && i ? c.clone().multiplyScalar(.6) : c))) };
const isCord = r => r.f === 'Cord', isRod = r => r.f === 'Rod' || r.f === 'Tube', flat = b => b.s.y < .55 * Math.max(b.s.x, b.s.z);

// ---- parts joined: where one goes on the other follows from how they are joined and what they are
const JOIN = {
  // a cord along a pole bends it, like a bow
  string(a, b) { const L = b.long, d = Math.max(L / 34, .012) / 2, c = colourOf(b); return join([tint(tube([[0, 0, 0], [L * .13, L * .25, 0], [L * .17, L * .5, 0], [L * .13, L * .75, 0], [0, L, 0]], d), c), tint(tube([[0, L * .02, 0], [0, L * .5, 0], [0, L * .98, 0]], d * .35, 2), colourOf(a))]) },
  wrap(g, cord) { const b = box(g), y = b.b.min.y + b.s.y * .8, R = Math.min(Math.max(b.s.x, b.s.z) * .55, b.most * .09) + b.most * .008, t = b.most * .008; return join([g, ...[0, 1, 2].map(i => tint(new T.TorusGeometry(R, t, 5, 14).rotateX(Math.PI / 2).translate(b.c.x, y + i * t * 2.2, b.c.z), colourOf(cord)))]) },
  // several of the same around a middle: sails, spokes, paddles, cogs
  ring(one, n, hub0) { const g = floor(one), s = box(g), H0 = box(hub0), hub = !flat(H0) && H0.s.y < s.s.y * 1.25 ? grow(hub0, s.s.y * 1.25 / H0.s.y) : hub0, h = box(hub), r0 = Math.min(s.s.y * .12, h.most * .2), y = flat(h) ? h.b.max.y + s.s.y + r0 : h.b.max.y * .97, z = h.b.max.z + s.s.z * .6 + h.most * .02; const o = [hub]; for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2, tilt = put(g, 0, r0, 0, 0, .35, 0); o.push(put(tilt, h.c.x, y, z, 0, 0, a)) } return floor(join(o)) },
  turning(ga, gb) { const a = box(ga), b = box(gb);
    if (flat(b)) return join([gb, put(ga, b.c.x - a.c.x, b.b.max.y - a.b.min.y, b.c.z - a.c.z)]);           // one lies and turns on the other
    const up = flat(a) ? put(ga, 0, 0, 0, Math.PI / 2, 0, 0) : ga, u = box(up);                              // a wheel stands at the end of its axle
    return floor(join([gb, put(up, b.c.x - u.c.x, b.b.max.y * .9 - u.c.y, b.b.max.z - u.b.min.z + b.most * .01)])) },
  set(ra, ga, gb) { const a = box(ga), b = box(gb);
    if (!flat(b) && b.s.y > 2.2 * Math.max(b.s.x, b.s.z) && ra.f && ra.f !== 'Rod') { const s = put(ga, 0, 0, 0, 0, 0, -Math.PI / 2), q = box(s); return floor(join([gb, put(s, b.c.x - q.b.min.x - q.s.x * .28, b.b.max.y * .93 - q.c.y, b.c.z - q.c.z)])) }  // an axe head
    return JOIN.beside(ga, gb) },
  beside(g1, g2) { const [ga, gb] = seen(g1, g2), a = box(ga), b = box(gb); return floor(join([gb, put(ga, b.b.max.x - a.b.min.x - Math.min(a.s.x, b.s.x) * .2, b.b.min.y - a.b.min.y, b.b.max.z - a.b.max.z)])) },
  // two of the same: one on each side
  pair(one, gb) { const g = put(one, 0, 0, 0, 0, Math.PI / 2, 0), a = box(g), b = box(gb); return floor(join([put(gb, 0, a.s.y * .35 - b.b.min.y, 0), put(g, b.b.max.x - a.b.min.x, -a.b.min.y, b.c.z - a.c.z), put(g, b.b.min.x - a.b.max.x, -a.b.min.y, b.c.z - a.c.z)])) },
  tip(ga, gb) { const a = box(ga), b = box(gb); return floor(join([gb, put(ga, b.c.x - a.c.x, b.b.max.y - a.b.min.y - a.s.y * .25, b.c.z - a.c.z)])) },
};
const memo = new Map();
const make = r => { const k = JSON.stringify(r); if (!memo.has(k)) memo.set(k, floor(build(r))); return memo.get(k) };
function build(r) {
  if (r.f) return single(r);
  if (r.each) { const g = make(r.each), b = box(g), n = Math.min(16, r.n), w = Math.ceil(Math.sqrt(n)), o = []; for (let i = 0; i < n; i++) o.push(put(g, (i % w) * b.s.x * 1.12, 0, (i / w | 0) * b.s.z * 1.25)); return join(o) }
  if (r.skin) { // a closed room: a skin over a frame
    const w = Math.cbrt(r.m3) * 1.15, h = w * .62, c = colourOf(leaf(r.skin)), dark = c.clone().multiplyScalar(.72), f = r.frame ? colourOf(leaf(r.frame)) : dark, t = w * .035, o = [];
    o.push(tint(new T.BoxGeometry(w, h, w * 1.15).translate(0, h / 2, 0), c));
    const s = new T.Shape([[-w * .6, 0], [w * .6, 0], [0, w * .5]].map(p => new T.Vector2(...p))); o.push(tint(new T.ExtrudeGeometry(s, { depth: w * 1.3, bevelEnabled: false }).translate(0, h, -w * .65), dark));
    for (const x of [-1, 1]) for (const z of [-1, 1]) o.push(tint(new T.CylinderGeometry(t, t, h, 6).translate(x * w * .5, h / 2, z * w * .575), f));
    o.push(tint(new T.BoxGeometry(w * .26, h * .66, w * .02).translate(0, h * .33, w * .58), new T.Color('#2b211a'))); return join(o) }
  const { a, b, by } = r;
  if (isCord(b) && isRod(a)) return JOIN.string(b, a);
  if (isCord(a) && isRod(b)) return JOIN.string(a, b);
  if (isCord(b)) return JOIN.wrap(make(a), b);
  if (isCord(a)) return JOIN.wrap(make(b), a);
  const ga = make(a), gb = make(b);
  if (a.each && a.n >= 3) return JOIN.ring(make(a.each), Math.min(16, a.n), gb);
  if (b.each && b.n >= 3) return JOIN.ring(make(b.each), Math.min(16, b.n), ga);
  if (a.each && a.n === 2 && !b.each) return JOIN.pair(make(a.each), gb);
  if (b.each && b.n === 2 && !a.each) return JOIN.pair(make(b.each), ga);
  if (by === 'Pivot') return JOIN.turning(ga, gb);
  if (by === 'Socket') return JOIN.set(a, ga, gb);
  const A = box(ga), B = box(gb);
  if (B.s.y > 2 * Math.max(B.s.x, B.s.z) && A.most < .45 * B.s.y) return JOIN.tip(ga, gb);
  if (A.s.y > 2 * Math.max(A.s.x, A.s.z) && B.most < .45 * A.s.y) return JOIN.tip(gb, ga);
  return JOIN.beside(ga, gb);
}
const leaf = r => r.f ? r : leaf(r.a || r.each || r.skin);
/// The materials in it, the ones there is most of first.
const stuffs = r => { const m = new Map(), go = (r, k) => { if (!r) return; if (r.f) m.set(r.of, (m.get(r.of) || 0) + k * (r.litres || 0)); else if (r.each) go(r.each, k * r.n); else if (r.skin) { go(r.skin, k); go(r.frame, k) } else { go(r.a, k); go(r.b, k) } }; go(r, 1); return [...m].sort((a, b) => b[1] - a[1]).map(x => x[0]) };
/// Its shape, made to fit a cube of this size and standing in its middle.
const fit = (r, size) => { const g = make(r).clone(), b = box(g), k = size / b.most; g.translate(-b.c.x, -b.b.min.y, -b.c.z); g.scale(k, k, k); return g };
return { fit, stuffs, colourOf };
})();
