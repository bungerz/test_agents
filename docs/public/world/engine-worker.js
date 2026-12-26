// Runs one world. The page talks to it only through these few questions; the engine itself is view/src/lib.rs.
self.runWorld = async bytes => {
  const e = (await WebAssembly.instantiate(bytes, {})).instance.exports;
  const read = n => JSON.parse(new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.out(), n)));
  const put = b => { const at = e.room(b.length); new Uint8Array(e.memory.buffer, at, b.length).set(b); }; // room() may move the memory
  let seen = 0;
  const show = () => { const b = read(e.book(seen)); seen = b.n; return { ...read(e.look()), kinds: b.kinds, news: b.new }; };
  return {
    start: m => { e.new(m.seed, m.size, 16); seen = 0; return { land: read(e.land()), ...show() }; },
    load: m => { put(new Uint8Array(m.world)); e.load(); seen = read(e.book(0)).n; return show(); },
    save: () => { const n = e.save(); return { world: new Uint8Array(e.memory.buffer, e.saved(), n).slice().buffer }; },
    years: m => { for (let i = 0; i < 4 * m.n; i++) e.season(); return show(); },
    home: m => ({ home: read(e.home(m.who)) }),
    follow: m => ({ ok: e.follow(m.home, m.way), ...show() }),
    carry: m => ({ ok: e.carry(m.from, m.way, m.to), ...show() }),
  };
};
