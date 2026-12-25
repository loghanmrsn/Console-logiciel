// Run from rust-ciel: node tools/ville.mjs [optional full panorama.png].
// Original pixel tiles. The units of the ground, sprites and collision file
// are respectively 3, 2/0.68 and 1 Godot world units. Nothing runs on the Pi.
import { readFileSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
const rows = (file) =>
  readFileSync('assets/' + file + '.txt', 'utf8')
    .trim()
    .split('\n')
    .map((l) => l.split(' '));
const bodies = rows('courtyard');
const atlas = Object.fromEntries(rows('atlas').map(([id, ...r]) => [id, r.map(Number)]));
const round = Math.round,
  sin = Math.sin,
  cos = Math.cos,
  tau = Math.PI * 2;
let seed = 475;
const rand = (n) => (((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296) * n) | 0;
const surface = (w, h) => ({ w, h, p: new Uint32Array(w * h) });
let S;
const colors = new Map();
function ink(c) {
  if (typeof c === 'number') return c;
  if (!colors.has(c))
    colors.set(
      c,
      ((parseInt(c.slice(4), 16) << 16) |
        (parseInt(c.slice(2, 4), 16) << 8) |
        parseInt(c.slice(0, 2), 16) |
        0xff000000) >>>
        0,
    );
  return colors.get(c);
}
function box(x, y, w, h, c) {
  x = round(x);
  y = round(y);
  w = round(w);
  h = round(h);
  const a = Math.max(0, x),
    b = Math.min(S.w, x + w);
  if (a >= b) return;
  c = ink(c);
  for (let i = Math.max(0, y); i < Math.min(S.h, y + h); i++) S.p.fill(c, i * S.w + a, i * S.w + b);
}
const dot = (x, y, c) => box(x, y, 1, 1, c);
function oval(x, y, w, h, c) {
  for (let i = -h; i <= h; i++) {
    const r = round(w * Math.sqrt(1 - (i * i) / (h + 0.2) ** 2));
    box(x - r, y + i, 2 * r + 1, 1, c);
  }
}
function line(x, y, a, b, c, k = 1) {
  const n = Math.max(Math.abs(x - a), Math.abs(y - b), 1);
  for (let i = 0; i <= n; i++) box(x + ((a - x) * i) / n, y + ((b - y) * i) / n, k, k, c);
}
function paste(img, x, y, k = 1) {
  for (let j = 0; j < img.h; j++)
    for (let i = 0; i < img.w; i++) {
      const p = img.p[j * img.w + i];
      if (p) box(x + i * k, y + j * k, k, k, p);
    }
}
function png(path, img) {
  const u = (n) => {
    const b = Buffer.alloc(4);
    b.writeUInt32BE(n >>> 0);
    return b;
  };
  function chunk(tag, data) {
    const payload = Buffer.concat([Buffer.from(tag), data]);
    let c = -1;
    for (const b of payload) {
      c ^= b;
      for (let i = 0; i < 8; i++) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
    return Buffer.concat([u(data.length), payload, u(~c)]);
  }
  const raw = Buffer.alloc(img.h * (1 + 4 * img.w));
  for (let y = 0; y < img.h; y++)
    Buffer.from(img.p.buffer, y * 4 * img.w, img.w * 4).copy(raw, 1 + y * (1 + img.w * 4));
  writeFileSync(
    path,
    Buffer.concat([
      Buffer.from('89504e470d0a1a0a', 'hex'),
      chunk('IHDR', Buffer.concat([u(img.w), u(img.h), Buffer.from([8, 6, 0, 0, 0])])),
      chunk('IDAT', deflateSync(raw, { level: 9 })),
      chunk('IEND', Buffer.alloc(0)),
    ]),
  );
}
const dark = '334352',
  slate = '485765',
  white = 'fff1cc',
  sun = 'f5be68',
  wood = 'ab6747',
  brick = '8c5141',
  gold = 'dc9249';
const font = [
  '0e11111f111111',
  '1e11111e11111e',
  '0f10101010100f',
  '1e11111111111e',
  '1f10101e10101f',
  '1f10101e101010',
  '0f10101711110f',
  '1111111f111111',
  '0e04040404040e',
  '0702020212120c',
  '11121418141211',
  '1010101010101f',
  '111b1515111111',
  '11191513111111',
  '0e11111111110e',
  '1e11111e101010',
  '0e11111115120d',
  '1e11111e141211',
  '0f10100e01011e',
  '1f040404040404',
  '1111111111110e',
  '11111111110a04',
  '11111115151b11',
  '11110a040a1111',
  '11110a04040404',
  '1f01020408101f',
];
function label(x, y, text, c = white, k = 1) {
  x = round(x - ((text.length * 6 - 1) * k) / 2);
  for (const ch of text) {
    const f = font[ch.normalize('NFD').charCodeAt(0) - 65];
    if (f)
      for (let j = 0; j < 7; j++)
        for (let i = 0; i < 5; i++)
          if (parseInt(f.slice(j * 2, j * 2 + 2), 16) & (16 >> i)) box(x + i * k, y + j * k, k, k, c);
    if (ch === 'É') line(x + 2 * k, y - 2 * k, x + 3 * k, y - 3 * k, c, k);
    x += 6 * k;
  }
}
// Reusable tiles for the streets and gardens
function bush(x, y, r, v = 0) {
  const a = [
    ['35625a', '47795d', '649956', '90b958', 'bdd774'],
    ['38575a', '3a7869', '4b9275', '73b489', 'a3d496'],
    ['664e41', '996539', 'bf813e', 'e6a650', 'ffcf70'],
  ][v];
  for (let i = 0; i < 4; i++)
    oval(x - i * 0.37, y - i * r * 0.17, r - i * r * 0.11, round((r - i * r * 0.14) * 0.79), a[i]);
  for (let i = 0; i < r * 1.6; i++) {
    let b = rand(r * 2) - r,
      j = rand(r) - r * 0.8;
    if (b * b + j * j < r * r * 0.8) box(x + b, y + j, 2 + rand(2), 1, a[rand(3) + 2]);
  }
}
function tree(x, y, r, v = 0) {
  oval(x, y, r, round(r * 0.32), '50835b');
  box(x - 3, y - r, 7, r, dark);
  box(x - 2, y - r, 4, r, wood);
  for (let a of [-1, 1]) line(x, y - 5, x + a * r * 0.6, y - r, dark, 2);
  for (const [a, b, k] of [
    [0, 0, 1],
    [-0.53, -0.2, 0.53],
    [0.58, -0.26, 0.55],
    [-0.25, -0.61, 0.64],
    [0.27, -0.8, 0.47],
  ])
    bush(x + a * r, y - r * 1.15 + b * r, round(r * k), v);
}
function flowers(x, y) {
  for (let i = -1; i < 2; i++) {
    const u = x + i * 4,
      j = y - rand(4);
    box(u, j, 1, 5, '52855c');
    box(u - 1, j + 3, 3, 1, '649454');
    box(u - 1, j, 3, 2, i === 0 ? 'ee8469' : white);
    dot(u, j + 1, gold);
  }
}
function lamp(x, y) {
  box(x - 3, y - 3, 7, 4, dark);
  box(x - 2, y - 9, 5, 7, slate);
  box(x - 1, y - 36, 3, 29, dark);
  box(x - 1, y - 30, 1, 19, '90a8a6');
  box(x - 4, y - 42, 9, 12, dark);
  box(x - 3, y - 41, 7, 8, sun);
  box(x - 2, y - 40, 4, 6, white);
  box(x - 6, y - 43, 13, 2, dark);
  for (let i = 0; i < 5; i++) box(x - i, y - 48 + i, 1 + 2 * i, 1, dark);
  box(x - 1, y - 31, 3, 2, gold);
}
function bench(x, y, w) {
  for (const i of [-1, 1]) box(x + i * (w / 2 - 4), y - 13, 2, 14, dark);
  for (const j of [0, 4, 9]) {
    box(x - w / 2, y - 14 + j, w, 4, brick);
    box(x - w / 2, y - 14 + j, w, 2, 'ca8655');
    box(x - w / 2, y - 14 + j, w, 1, 'efb96d');
  }
}
function flag(x, y, v) {
  box(x, y - 47, 2, 48, dark);
  oval(x, y - 47, 2, 2, sun);
  for (let i = 0; i < 22; i++)
    box(
      x + i + 2,
      y - 45 + sin(i * 0.28) * 2,
      1,
      13,
      v ? '466095' : ['325f9c', 'fff9e4', 'd4524b'][Math.floor(i / 7.5)],
    );
  if (v) for (let i = 0; i < 10; i++) dot(x + 13 + 4 * sin(i * 0.628), y - 39 + 4 * cos(i * 0.628), sun);
}
// Slate / zinc / tile / plum / copper / straw / glass
const roofs = [
  ['314256', '485c75', '617893', '879bb0'],
  ['335259', '466e76', '61929a', '90b7af'],
  ['813f40', 'a95145', 'c96b50', 'ed9764'],
  ['4c3a58', '685173', '926a85', 'c79297'],
  ['305557', '38796e', '50a188', '81c3a1'],
  ['945938', 'b6733c', 'dc9450', 'f6bb6a'],
  ['38526c', '497691', '629bbc', '95c6d6'],
];
function windowPane(x, y, w, h, lit = false) {
  box(x - 2, y - 2, w + 4, h + 5, 'aa8568');
  box(x - 2, y - 2, w + 4, h + 3, white);
  box(x, y, w, h, dark);
  box(x + 2, y + 2, w - 4, h - 4, lit ? 'cd8350' : '48748a');
  box(x + 2, y + 5, w - 4, h - 8, lit ? 'ffce79' : '6698a8');
  for (let i = 0; i < 2; i++)
    line(
      x + 4 + i * 4,
      y + h - 5,
      x + 4 + i * 4 + Math.min(w - 14, h - 11),
      y + h - 5 - Math.min(w - 14, h - 11),
      lit ? white : '93c1c6',
      2,
    );
  box(x + Math.floor(w / 2) - 1, y, 2, h, dark);
  box(x, y + 5, w, 2, dark);
  box(x - 3, y + h, w + 6, 2, white);
}
function gate(x, y, c) {
  box(x - 18, y - 37, 37, 37, dark);
  box(x - 16, y - 35, 33, 34, c);
  for (let i of [-15, 1]) {
    box(x + i, y - 32, 15, 30, dark);
    box(x + i + 2, y - 30, 11, 22, '496476');
    box(x + i + 2, y - 28, 11, 3, '7796a1');
    line(x + i + 3, y - 19, x + i + 10, y - 26, 'a1c4c6', 2);
    box(x + i + 6, y - 15, 3, 5, sun);
  }
  box(x - 19, y - 2, 39, 2, 'ead5af');
  box(x - 21, y, 43, 2, '987e66');
  box(x - 19, y, 39, 1, 'f7e3bb');
}
function roof(x, y, w, h, v, hip = 0) {
  const a = roofs[v];
  for (let i = 0; i < h; i++) {
    const l = round(hip * (1 - i / h));
    box(x + l, y + i, w - 2 * l, 1, i % 5 === 4 ? a[1] : i % 5 === 0 ? a[3] : a[2]);
    for (let j = x + (Math.floor(i / 5) % 2) * 4 + 2; j < x + w - l - 1; j += 8)
      if (j > x + l) dot(j, y + i, a[1]);
    if (l > 0) {
      box(x + l, y + i, 3, 1, a[3]);
      box(x + w - 4 - l, y + i, 4, 1, a[0]);
    }
  }
  box(x + hip - 1, y - 2, w - hip * 2 + 2, 3, a[0]);
  box(x + hip, y - 1, w - hip * 2, 2, a[3]);
  box(x - 1, y + h, w + 2, 4, a[0]);
  box(x, y + h, w, 1, a[3]);
}
function gable(x, y, w, h, v) {
  for (let i = 0; i < h; i++) {
    const r = round((w * i) / h);
    box(x - r, y + i, r * 2 + 1, 1, i % 5 === 0 ? 'dfbb8a' : 'f4d9ac');
    for (const a of [-1, 1]) {
      box(x + a * r - 3, y + i - 2, 7, 4, roofs[v][0]);
      box(x + a * r - 2, y + i - 3, 5, 2, roofs[v][3]);
    }
  }
}
function awning(x, y, w, c) {
  for (let i = 0; i < w; i += 6) {
    const a = i % 12 === 0 ? c : white;
    box(x + i, y + 2, 6, 9, dark);
    box(x + i, y, 6, 7, a);
    oval(x + i + 2, y + 7, 3, 2, a);
  }
}
function sign(x, y, name, c, k = 1) {
  let w = name.length * 6 * k + 16;
  box(x - w / 2 - 2, y - 2, w + 4, k * 7 + 11, dark);
  box(x - w / 2, y, w, k * 7 + 7, c);
  box(x - w / 2, y, w, 1, sun);
  label(x, y + 4, name, white, k);
}
function clock(x, y, r) {
  oval(x, y, r + 2, r + 2, dark);
  oval(x, y, r, r, white);
  line(x, y, x, y - r + 2, dark);
  line(x, y, x + r - 3, y + 1, dark);
}
// Individual silhouettes and street-level details. Bottom centre is the door.
const front = {
  5: ['BOULANGERIE', 5, 96, 'c07a50'],
  6: ['ÉPICERIE', 4, 90, 'c29062'],
  7: ['PHARMACIE', 1, 82, '81ac9c'],
  8: ['LA POSTE', 0, 98, 'd49862'],
  9: ['CAFÉ', 2, 90, 'ba674d'],
  10: ['CTF', 6, 88, '5889a4'],
  11: ['MAIRIE', 0, 95, 'cfa274'],
  12: ['MÉDIATHÈQUE', 4, 88, '609995'],
  13: ['BIBLIOTHÈQUE', 2, 91, 'c78660'],
  14: ['FLEURISTE', 3, 95, 'bf7d84'],
  16: ['RESTAURANT', 2, 95, 'bb6754'],
  17: ['STUDIO WEB', 3, 85, 'ad7693'],
  80: ['INFORMATIQUE', 1, 50, '6d9d94'],
  81: ['SERVEURS', 0, 50, '7488a3'],
  82: ['RÉSEAU', 2, 50, 'c37350'],
};
function shop(id, x, y, w) {
  const [name, v, h, c] = front[id],
    a = roofs[v],
    mini = id >= 80;
  const l = x - w / 2,
    t = y - h,
    r = l + w,
    band = mini ? 5 : [10, 12, 17, 7].includes(id) ? 21 : 32;
  const wall = [6, 7, 11, 12, 16, 80].includes(id)
    ? 'f0d7ac'
    : [10, 17, 81].includes(id)
      ? 'aabec3'
      : 'ebbd8d';
  box(l, t + 6, w, h - 6, dark);
  box(l + 2, t + 6, w - 4, h - 9, wall);
  box(l + 2, y - 8, w - 4, 5, c);
  for (let i = 0; i < w / 3; i++) box(l + 2 + rand(w - 9), t + 7 + rand(h - 16), 4, 1, c);
  for (const b of [l + 2, r - 9]) {
    box(b, t + 5, 7, h - 8, c);
    for (let j = t + 10; j < y - 5; j += 7) box(b, j, 6, 2, wall);
  }
  const per = mini || w < 160 ? 1 : 2,
    d = (w / 2 - 37) / per;
  for (const side of [-1, 1])
    for (let i = 0; i < per; i++) {
      const u = round(x + side * (23 + (i + 0.5) * d));
      const ww = round(d - 6);
      windowPane(u - Math.floor(ww / 2), y - 32, ww, 23, [5, 6, 9, 16].includes(id));
      if ([5, 6, 9, 14, 16].includes(id))
        awning(u - Math.floor((ww + 6) / 12) * 6, y - 37, Math.floor((ww + 6) / 12) * 12, a[1]);
      if ([5, 14, 16].includes(id)) flowers(u, y - 12);
      if ([13, 12].includes(id))
        for (let j = 0; j < 7; j++) box(u - 13 + j * 4, y - 17 + rand(3), 3, 6, roofs[(j + v) % 6][2]);
      if (id === 81)
        for (let j = 0; j < 4; j++) {
          box(u - 12, y - 25 + j * 4, 24, 3, dark);
          dot(u + 9, y - 24 + j * 4, sun);
        }
      if (id === 80) {
        box(u - 10, y - 25, 20, 12, dark);
        box(u - 8, y - 23, 16, 8, '8bd1c0');
        box(u - 6, y - 13, 12, 2, slate);
      }
      if (id === 82)
        for (let j = 0; j < 4; j++) {
          box(u - 12 + j * 6, y - 22, 5, 6, dark);
          box(u - 11 + j * 6, y - 23, 2, 2, sun);
        }
    }
  if (!mini) {
    box(l + 2, t + band + 3, w - 4, 5, c);
    roof(
      l - 2,
      t + 3,
      w + 4,
      band,
      v,
      [7, 10, 12, 17].includes(id) ? 0 : [6, 8, 11, 13].includes(id) ? 24 : 8,
    );
    if ([5, 9, 16].includes(id)) {
      box(l + 24, t - 4, 11, 18, brick);
      box(l + 22, t - 5, 15, 4, dark);
      box(l + 24, t - 1, 4, 14, c);
    }
    if ([5, 6, 9, 13, 16].includes(id))
      for (let i of [-1, 1]) {
        const u = x + i * (id === 6 ? 38 : 49);
        gable(u, t + 7, 14, 12, v);
        windowPane(u - 8, t + 19, 16, 12, true);
      }
    if ([7, 10, 12, 17].includes(id)) {
      for (let j = l + 10; j < r - 28; j += 29) windowPane(j, t + band + 10, 20, 12);
      box(l - 2, t + band + 24, w + 4, 3, dark);
      for (let j = l + 12; j < r - 23; j += 25) {
        box(j, t + 9, 21, 11, dark);
        box(j + 1, t + 10, 19, 6, '679ca8');
        box(j + 10, t + 9, 1, 10, white);
      }
    }
    if ([5, 8, 11, 13, 14].includes(id)) {
      box(x - 23, t + 21, 47, 24, wall);
      gable(x, t - 6, 29, 25, v);
      if (id === 11 || id === 13) clock(x, t + 17, 9);
      if (id === 5) {
        oval(x, t + 18, 11, 5, wood);
        oval(x, t + 16, 10, 4, sun);
        for (let i of [-4, 0, 4]) line(x + i, t + 13, x + i + 2, t + 16, white);
      }
      if (id === 8) {
        box(x - 13, t + 11, 27, 17, wood);
        box(x - 12, t + 12, 25, 15, sun);
        line(x - 12, t + 12, x, t + 21, brick);
        line(x + 12, t + 12, x, t + 21, brick);
      }
      if (id === 14) {
        for (let j = 0; j < 5; j++)
          oval(x + 7 * sin((j * tau) / 5), t + 17 + 7 * cos((j * tau) / 5), 5, 5, 'cf7176');
        oval(x, t + 17, 4, 4, sun);
      }
    }
    if (id === 7) {
      box(x - 7, t - 6, 14, 34, white);
      box(x - 17, t + 4, 34, 14, white);
      box(x - 5, t - 4, 10, 30, '268363');
      box(x - 15, t + 6, 30, 10, '268363');
    }
    if (id === 10) {
      box(l + 2, t - 11, 23, 47, dark);
      for (let i = 0; i < 6; i++) box(l + 5, t - 7 + i * 6, 17, 3, '8ccecb');
    }
    if (id === 17) {
      box(x - 21, t - 10, 42, 28, dark);
      box(x - 18, t - 7, 36, 22, '65527d');
      for (let i of [-1, 1]) {
        line(x + 6 * i, t - 2, x + 13 * i, t + 3, white, 2);
        line(x + 6 * i, t + 8, x + 13 * i, t + 3, white, 2);
      }
      line(x + 2, t - 4, x - 2, t + 11, sun, 2);
    }
    if (id === 12) {
      box(l, t - 4, 27, 69, a[0]);
      for (let i = 0; i < 4; i++) box(l + 3 + i * 6, t + 1, 3, 59, a[3]);
    }
    if (id === 11)
      for (let d of [-33, -84, 27, 78]) {
        box(x + d, y - 51, 7, 49, white);
        box(x + d - 2, y - 6, 11, 4, 'cf9971');
      }
  }
  gate(x, y, a[1]);
  sign(x, y - (mini ? 48 : 53), name, a[0], !mini && name.length < 10 ? 2 : 1);
}
function civic(x, y, w, school) {
  const v = school ? 2 : 0,
    l = x - w / 2;
  if (school) x -= 177;
  box(l, y - 74, w, 74, dark);
  box(l + 2, y - 71, w - 4, 68, school ? 'dfba91' : 'e1c19f');
  roof(l - 2, y - 103, w + 4, 30, v, 15);
  for (let i = l + 15; i < l + w - 10; i += 31) {
    for (const a of [-59, -30]) windowPane(i - 9, y + a, 18, 18, !school && rand(3));
    box(i + 13, y - 68, 3, 65, school ? 'a15d48' : white);
    if (!school && i > l + 40 && i < l + w - 40) {
      gable(i, y - 99, 12, 12, v);
      windowPane(i - 6, y - 88, 12, 10);
    }
  }
  box(l, y - 36, w, 3, white);
  if (school) {
    box(x - 72, y - 94, 144, 94, brick);
    box(x - 68, y - 90, 136, 86, 'bc6a51');
    for (let i = -54; i <= 54; i += 18) windowPane(x + i - 6, y - 84, 12, 20);
    roof(x - 76, y - 104, 152, 9, 0);
    for (let i of [-52, 30]) windowPane(x + i, y - 37, 22, 32);
    clock(x + 87, y - 84, 12);
    flag(x - 90, y - 77, false);
    sign(x, y - 54, 'LYCÉE LOUISE MICHEL', dark);
  } else {
    for (let i of [-1, 1]) {
      const u = x + i * (w / 2 - 22);
      box(u - 21, y - 86, 42, 86, 'e6c19a');
      roof(u - 24, y - 104, 48, 25, 0, 19);
      for (let j = 0; j < 2; j++) windowPane(u - 11, y - 67 + j * 36, 22, 22, true);
    }
    gable(x, y - 106, 43, 32, 0);
    box(x - 37, y - 76, 75, 73, 'f4d5a4');
    clock(x, y - 80, 10);
    for (let i of [-32, 26]) box(x + i, y - 56, 6, 56, white);
    sign(x, y - 64, 'RITZ', dark, 2);
    awning(x - 24, y - 43, 48, '983e41');
  }
  gate(x, y, wood);
}
// Round basin, rings of spray, moving glints and ripples.
function fountain(f) {
  for (const [y, w, h, c] of [
    [50, 33, 31, dark],
    [48, 32, 31, '947d70'],
    [45, 33, 30, 'c5aa8b'],
    [43, 33, 30, 'f6deaf'],
    [43, 30, 27, slate],
    [44, 29, 25, '357a90'],
    [46, 28, 23, '4396a9'],
    [48, 25, 19, '5abac1'],
  ])
    oval(38, y, w, h, c);
  for (let i = 0; i < 18; i++)
    line(
      38 + 30 * sin((i * tau) / 18),
      43 + 27 * cos((i * tau) / 18),
      38 + 33 * sin((i * tau) / 18),
      43 + 30 * cos((i * tau) / 18),
      'ac917a',
    );
  for (let i = 0; i < 12; i++) {
    const t = (i * tau) / 12,
      u = 38 + 21 * sin(t),
      v = 45 + 17 * cos(t);
    oval(u, v, 4, 2, '89dfe0');
    oval(u, v, 2, 1, '4599aa');
    for (let j = 0; j <= 32; j++) {
      const k = j / 32;
      box(
        38 + (u - 38) * k,
        24 + (v - 24) * k - 72 * k * (1 - k),
        2,
        2,
        (j + i + f) % 8 < 3 ? 'ffffff' : '80dcf7',
      );
    }
  }
  oval(38, 45, 11, 6, dark);
  oval(38, 43, 11, 5, 'cfb38e');
  box(34, 24, 9, 19, wood);
  box(35, 24, 5, 19, 'f4d496');
  oval(38, 26, 12, 7, wood);
  oval(38, 23, 13, 6, 'ffe5b6');
  oval(38, 22, 11, 4, '5bc5cf');
  for (let j = 0; j < 5; j++)
    line(31 + 4 * j, 26, 31 + 4 * j, 32 + round(2 * sin((f * tau) / 24 + j)), 'cbfafa');
  box(36, 8, 5, 15, '75d8e2');
  box(37, 6, 2, 15, 'e8ffff');
  for (let i = 0; i < 10; i++) box(38 + sin(i * 4) * 8, 3 + ((f + i * 7) % 17), 1, 2, 'edfffe');
}
function prop(id, x, y, w) {
  if (front[id]) return shop(id, x, y, w);

  if (id === 20) {
    for (const i of [-63, 0, 63]) {
      const v = i < 0 ? 2 : i === 0 ? 0 : 4,
        h = i < 0 ? 63 : i === 0 ? 83 : 71;
      box(x + i - 30, y - h, 60, h, dark);
      box(x + i - 28, y - h, 56, h - 3, i === 0 ? 'ced1ba' : 'ecc79a');
      roof(x + i - 32, y - h - 23, 64, 23, v, i < 0 ? 5 : 21);
      for (let j of [-14, 14]) windowPane(x + i + j - 8, y - h + 10, 16, 15, true);
      windowPane(x + i - 22, y - 24, 44, 16);
      bush(x + i, y - 5, 10);
    }
    return;
  }
  if ([3, 4, 52, 53, 54, 55].includes(id)) return bench(x, y, id >= 52 ? 56 : 44);
  if (id === 2 || id === 32 || id === 38) return flag(x - 1, y, id === 38);
  if (id === 19 || id === 18 || id === 21) {
    const bus = id === 21;
    const w = bus ? 66 : 48;
    for (let i of [-1, 1]) box(x + i * (w / 2 - 3), y - 23, 3, 24, brick);
    box(x - w / 2, y - 33, w, 24, wood);
    box(x - w / 2 + 2, y - 31, w - 4, 20, bus ? '679baa' : 'edc782');
    if (bus) bench(x, y - 1, 45);
    else
      for (let i = 0; i < 3; i++) {
        box(x - 18 + i * 13, y - 24, 10, 11, white);
        dot(x - 14 + i * 13, y - 23, brick);
      }
    sign(x, y - 40, bus ? 'BUS' : id === 19 ? 'MISSIONS' : 'RITZ', dark);
    return;
  }
  if (id === 22 || id === 23 || id === 24 || id === 25) {
    const w = [41, 139, 52, 58][id - 22];
    box(x - w / 2, y - 6, w, 6, '987961');
    box(x - w / 2, y - 7, w, 3, 'f3d9b7');
    for (let j = -w / 2 + 6; j < w / 2; j += 11) {
      bush(x + j, y - 8, 6);
      flowers(x + j, y - 10);
    }
    return;
  }
  if (id >= 56 && id <= 66) return lamp(x, y);
  if (id >= 67 && id <= 78) {
    if ([67, 69, 73, 75].includes(id)) {
      oval(x, y - 3, 11, 4, brick);
      box(x - 1, y - 16, 3, 14, wood);
      oval(x, y - 16, 12, 7, 'be6551');
      oval(x, y - 18, 9, 5, 'faac73');
      box(x - 1, y - 23, 3, 12, white);
    } else {
      box(x - 4, y - 8, 9, 9, wood);
      box(x - 4, y - 5, 9, 3, sun);
    }
    return;
  }
  if (id >= 43 && id <= 51) return tree(x, y - 9, 20, id % 3);
  if (id === 41 || id === 42) return bushes(x, y);
  if (id === 31 || id === 28 || id === 33 || id === 34) {
    box(x - 10, y - 18, 20, 19, brick);
    box(x - 9, y - 14, 18, 12, 'bd8055');
    for (let j of [-7, 6]) {
      bush(x + j, y - 20, 8, 1);
      flowers(x + j, y - 23);
    }
    return;
  }
  tree(x, y - 4, 13, id % 3);
}
function bushes(x, y) {
  for (let i = -1; i < 2; i++) {
    bush(x + i * 10, y - 12, 9, 1);
    flowers(x + i * 10, y - 15);
  }
}
// Landscape in ground pixels. Roads bend around the square and meet in T junctions.
const ground = (S = surface(1507, 1020));
const streets = [
  [
    [0, 231],
    [515, 231],
    [609, 263],
    [731, 319],
    [1201, 366],
    [1320, 366],
    [1507, 366],
  ],
  [
    [625, 0],
    [625, 213],
    [700, 333],
    [660, 493],
    [622, 606],
    [635, 725],
    [694, 862],
    [694, 1020],
  ],
  [
    [1092, 376],
    [1071, 481],
    [1066, 628],
    [1040, 712],
    [1100, 806],
  ],
  [
    [0, 712],
    [274, 712],
    [399, 675],
    [549, 703],
    [635, 725],
    [970, 725],
    [1100, 806],
    [1507, 806],
  ],
  [
    [1507, 208],
    [1350, 208],
    [1332, 234],
    [1332, 358],
  ],
];
const trails = [
  [
    [151, 456],
    [62, 410],
    [44, 470],
    [87, 538],
    [60, 604],
    [106, 623],
  ],
  [
    [316, 678],
    [316, 726],
    [288, 787],
    [185, 797],
    [148, 762],
    [72, 815],
    [51, 923],
    [122, 966],
  ],
  [
    [300, 114],
    [300, 356],
  ],
  [
    [125, 461],
    [598, 461],
  ],
  [
    [354, 339],
    [300, 339],
  ],
  [
    [300, 446],
    [300, 642],
    [341, 693],
  ],
  [
    [92, 621],
    [644, 621],
  ],
  [
    [873, 146],
    [873, 956],
  ],
  [
    [636, 534],
    [1083, 534],
  ],
  [
    [1134, 505],
    [1507, 505],
  ],
  [
    [1141, 675],
    [1507, 675],
  ],
  [
    [117, 963],
    [1481, 963],
  ],
  [
    [257, 716],
    [352, 798],
    [352, 977],
  ],
  [
    [1119, 269],
    [1335, 269],
  ],
  [
    [779, 207],
    [876, 230],
  ],
  [
    [678, 250],
    [865, 250],
    [1091, 285],
  ],
  [
    [715, 418],
    [776, 452],
    [873, 531],
    [984, 606],
    [1074, 613],
  ],
  [
    [760, 704],
    [793, 626],
    [873, 533],
    [942, 466],
    [1026, 457],
  ],
];
function distances(paths) {
  const d = new Float32Array(S.p.length).fill(9999);
  for (const path of paths)
    for (let i = 1; i < path.length; i++) {
      const [a, b] = path[i - 1],
        [u, v] = path[i],
        dx = u - a,
        dy = v - b;
      for (let y = Math.max(0, Math.min(b, v) - 70); y < Math.min(S.h, Math.max(b, v) + 70); y++)
        for (let x = Math.max(0, Math.min(a, u) - 70); x < Math.min(S.w, Math.max(a, u) + 70); x++) {
          const t = Math.max(0, Math.min(1, ((x - a) * dx + (y - b) * dy) / (dx * dx + dy * dy)));
          const n = x + y * S.w;
          d[n] = Math.min(d[n], Math.hypot(x - a - dx * t, y - b - dy * t));
        }
    }
  return d;
}
const road = distances(streets),
  walk = distances(trails);
for (let y = 0; y < S.h; y++)
  for (let x = 0; x < S.w; x++) {
    const i = x + y * S.w,
      r = road[i],
      p = walk[i],
      q = Math.hypot(x - 870, y - 534);
    const plaza = q < 122;
    const urban =
      (x < 571 && y < 188) ||
      (x < 563 && x > 112 && y > 306 && y < 615) ||
      (x > 695 && y < 219) ||
      (x > 1140 && y < 672) ||
      (x > 102 && y > 824 && y < 966);
    const seam = y % 9 === 0 || (x + 9 * (y % 18 < 9 ? 1 : 0)) % 18 === 0;
    let c =
      rand(110) === 0
        ? 'b1ca78'
        : cos(x * 0.042) + sin(y * 0.092) + cos((x - y) * 0.062) > 1
          ? '90b971'
          : '96bf76';
    if (urban || p < 17 || r < 52 || plaza) {
      c = seam ? 'c3b9a2' : y % 9 === 1 ? 'e6d6b7' : rand(23) ? 'dbcdb1' : 'd6c6ab';
      if (r < 53 && r > 50 && !urban && p > 17) c = '809c68';
      if (r < 36)
        c = r < 30 ? (rand(24) ? '667583' : '6c7d88') : r < 32 ? '465564' : r < 34 ? 'f5e1b5' : 'a49785';
      if (plaza) {
        const ring = Math.floor(q) % 18;
        c =
          ring === 0
            ? 'bf9c81'
            : ring === 1
              ? 'ffe9b8'
              : Math.floor(Math.atan2(x - 870, y - 534) * 32) % 2
                ? 'edd4ad'
                : 'e7ccaa';
        if (q < 89 || q > 106) c = seam ? 'c6ad94' : 'e4ceb0';
        if ((q > 84 && q < 89) || (q > 106 && q < 111)) c = q % 2 < 1 ? 'ad7c60' : 'c19271';
        if (q < 61) c = seam ? 'c19d7f' : 'dbb892';
        if (q < 57 && q > 48) c = q > 55 ? 'efd3a7' : q > 50 ? 'b48868' : 'f7ddae';
        if (q < 48) c = 'caa88b';
      }
    }
    S.p[i] = ink(c);
  }
for (const path of streets)
  for (let i = 1; i < path.length; i++) {
    const [x, y] = path[i - 1],
      [u, v] = path[i],
      n = round(Math.hypot(u - x, v - y) / 27);
    for (let j = 0; j < n; j++) {
      const t = (j + 0.2) / n,
        a = x + (u - x) * t,
        b = y + (v - y) * t;
      line(a, b, a + ((u - x) * 0.43) / n, b + ((v - y) * 0.43) / n, 'e1d7b2', 2);
    }
  }
for (const [x, y, k] of [
  [300, 231, 1],
  [873, 340, 1],
  [873, 725, 1],
  [352, 690, 1],
  [1210, 806, 1],
  [1067, 535, 0],
  [1261, 366, 1],
  [649, 534, 0],
  [625, 118, 0],
  [1300, 505, 0],
  [698, 964, 0],
]) {
  if (road[x + y * S.w] > 16) continue;
  for (let j = -24; j <= 24; j += 8)
    box(x + (k ? -13 : j), y + (k ? j : -13), k ? 26 : 5, k ? 5 : 26, 'f8edcd');
}
for (let j = 0; j < 4000; j++) {
  const x = rand(S.w),
    y = rand(S.h);
  if (![ink('96bf76'), ink('90b971')].includes(S.p[x + y * S.w])) continue;
  if (rand(9) === 0) flowers(x, y);
  else {
    box(x, y, 4, 1, '82ac6d');
    box(x + 1, y - 1, 2, 1, 'c0d17a');
  }
}
for (const [x, y, r] of [
  [903, 363, 8],
  [837, 710, 8],
  [1093, 753, 24],
  [1310, 260, 14],
  [660, 900, 15],
  [633, 317, 23],
]) {
  oval(x, y, r + 2, r + 2, 'e6d3ad');
  oval(x, y, r, r, '90b971');
}
// Pocket parks, planted medians and cobbled forecourts.
for (const [x, y, a, b] of [
  [56, 358, 37, 48],
  [50, 545, 22, 44],
  [231, 759, 52, 16],
  [66, 639, 26, 15],
  [411, 465, 45, 11],
  [267, 465, 38, 10],
  [1007, 217, 53, 11],
  [1410, 269, 41, 12],
  [433, 940, 22, 8],
  [874, 963, 33, 8],
  [1250, 679, 29, 9],
]) {
  if (road[x + y * S.w] < a * 0.5 + 36) continue;
  oval(x, y, a + 2, b + 2, 'ac9378');
  oval(x, y - 1, a + 2, b + 1, 'ffdfa7');
  oval(x, y - 1, a, b, '649459');
  oval(x, y, a - 3, b - 3, '96bf6a');
  for (let i = 0; i < (a * b) / 52; i++) {
    const u = rand(a * 1.6) - a * 0.8,
      v = rand(b * 1.4) - b * 0.7;
    if ((u / a) ** 2 + (v / b) ** 2 < 0.58) flowers(x + u, y + v);
  }
}
for (const [x, y, w] of [
  [228, 590, 193],
  [465, 590, 193],
  [1221, 473, 139],
  [1385, 473, 139],
  [1221, 647, 139],
  [1385, 647, 139],
  [870, 920, 193],
  [1111, 920, 193],
  [1355, 920, 193],
  [472, 920, 193],
  [228, 920, 193],
  [1230, 316, 117],
  [787, 173, 166],
]) {
  box(x - w / 2, y + 2, w, 4, 'a79c86');
  box(x - 16, y + 2, 32, 5, 'cfb598');
  box(x - 15, y + 2, 30, 1, white);
}
for (let i = 0; i < 38; i++) {
  const x = rand(1507),
    y = rand(1020);
  if (road[x + y * S.w] < 55 || walk[x + y * S.w] < 28 || S.p[x + y * S.w] !== ink('96bf76')) continue;
  for (let j = -1; j < 2; j++) flowers(x + j * 7, y + rand(4));
}
for (const [x, y, r] of [
  [770, 452, 38],
  [971, 451, 32],
  [770, 617, 35],
  [976, 618, 39],
  [1382, 260, 32],
  [1321, 758, 27],
]) {
  if (road[x + y * S.w] < 35) continue;
  oval(x, y, r, 19, '719459');
  oval(x, y - 2, r - 2, 18, 'b8cc79');
  oval(x, y - 2, r - 5, 15, '7caa61');
  for (let j = 0; j < 12; j++) flowers(x + rand(r * 1.5) - r * 0.75, y - 4 + rand(16) - 8);
}
// Gardens and railings around the hotel, with openings on the approach.
for (const [x, y, w] of [
  [21, 186, 245],
  [333, 186, 246],
  [106, 280, 161],
  [333, 280, 246],
]) {
  box(x, y - 8, w, 9, '496955');
  for (let i = 5; i < w; i += 11) bush(x + i, y - 5, 6);
}
for (const [x, y, w] of [
  [118, 173, 110],
  [482, 173, 110],
  [156, 333, 80],
  [482, 333, 110],
]) {
  box(x - w / 2, y - 35, w, 35, '526e5a');
  for (let i = -w / 2 + 10; i < w / 2; i += 20) tree(x + i, y - 6, 11, rand(2));
}
for (let j = 0; j < 46; j++) {
  const y = 320 + j * 14;
  if (road[y * 1507 + 19] > 54) tree(17 + rand(8), y, 11 + rand(8), rand(3));
}
for (let i = 0; i < 76; i++) {
  for (const y of [16, 1021])
    if (road[Math.min(1019, y) * 1507 + i * 20] > 40) tree(i * 20, y, 12 + rand(7), rand(2));
  if (i < 52)
    for (const x of [6, 1500]) if (road[i * 20 * 1507 + x] > 45) tree(x, i * 20, 13 + rand(7), rand(2));
}
civic(300, 110, 530, false);
box(276, 112, 48, 23, '9f4b4d');
for (const j of [278, 319]) box(j, 112, 2, 23, sun);
for (const [i, x] of [187, 340, 493].entries()) shop(80 + i, x, 417, 144);
box(272, 344, 56, 19, slate);
box(277, 346, 46, 16, '789797');
for (let j = 0; j < 5; j++) box(279 + j * 10, 347, 5, 14, '314859');
sign(300, 336, 'HALL A', dark);
for (let i = 0; i < 3; i++) {
  const x = 187 + i * 153;
  box(x - 72, 365, 144, 6, roofs[[1, 0, 2][i]][0]);
  for (let j = 0; j < 12; j++) box(x - 71 + 12 * j, 366, 10, 3, roofs[[1, 0, 2][i]][2]);
}
for (const [x, y, w] of [
  [178, 295, 54],
  [536, 297, 58],
  [215, 151, 35],
  [420, 151, 46],
])
  for (let i = 0; i < w; i += 9) bush(x + i, y, 6, 1);
png('assets/courtyard.png', ground);
const sprites = surface(2048, 1686),
  draws = [];
for (const [xx, yy, ww, hh, depth, id, dx, dy] of bodies) {
  if (id === '-') continue;
  const [x, y, w, h] = atlas[id],
    water = id === 'water';
  for (let i = 0; i < (water ? 24 : 1); i++) {
    const tw = water ? w / 6 : w,
      th = water ? h / 4 : h;
    const tile = (S = surface(Math.floor(tw / 2), Math.floor(th / 2)));
    if (water) fountain(i);
    else if (id === 'prop015') civic(265, 151, 524, true);
    else prop(+id.slice(4), round(-dx / 2), round(-dy / 2), Math.floor((ww * 0.68) / 2) * 2 - 4);
    S = sprites;
    paste(tile, x + (i % 6) * tw, y + Math.floor(i / 6) * th, 2);
    if (!i) draws.push([+depth, tile, round(xx * 0.68) + Number(dx), round(depth * 0.68) + Number(dy)]);
  }
}
png('assets/town.png', sprites);
const studio = (S = surface(136, 106));
shop(17, 68, 104, 116);
const facade = (S = surface(272, 212));
paste(studio, 0, 0, 2);
png('assets/ateliers/facade.png', facade);
draws.push([947, studio, round(3690 * 0.68) - 136, round(947 * 0.68) - 208]);
const city = (S = surface(3074, 2081));
for (let i = 0; i < city.p.length; i++)
  city.p[i] = ground.p[Math.floor((i % 3074) / 2.04) + Math.floor(Math.floor(i / 3074) / 2.04) * 1507];
for (const [, img, x, y] of draws.sort((a, b) => a[0] - b[0])) paste(img, x, y, 2);
if (process.argv[2]) png(process.argv[2], city);
const plan = surface(768, 594);
for (let i = 0; i < 768 * 520; i++)
  plan.p[i] = city.p[3074 * (Math.floor(i / 768) * 4 + 2) + (i % 768) * 4 + 2];
// Cartographic inset at 1:1, so that tiny shop signs do not create noise.
S = plan;
box(0, 520, 110, 74, 'a9c588');
for (let y = 0; y < 74; y++)
  for (let x = 0; x < 110; x++) {
    const i = round(((x + 0.5) * 1507) / 110) + round(((y + 0.5) * 1020) / 74) * 1507;
    if (road[i] < 47) dot(x, 520 + y, road[i] < 25 ? '65808a' : 'f2dbac');
    else if (walk[i] < 18) dot(x, 520 + y, 'f3dfa9');
  }
for (const [x, y, w, h] of [...bodies, [3690, 875, 170, 72]]) {
  if (w < 150 || h < 70 || h > 200) continue;
  const left = round((x - w) / 41),
    top = 520 + round((y - h) / 41);
  box(left, top, round(w / 20), round(h / 20) + 1, '52666b');
  box(left, top, round(w / 20), round(h / 20), 'da956b');
  box(left, top, round(w / 20), 1, 'ffe8b9');
}
oval(63, 558, 7, 7, 'ead1a2');
oval(63, 558, 4, 4, white);
oval(63, 558, 3, 3, '46849b');
png('assets/plan.png', plan);
