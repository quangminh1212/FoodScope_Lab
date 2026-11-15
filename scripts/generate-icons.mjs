// Generates the PNG icons and the Open Graph image from the same geometry as
// public/favicon.svg. Pure Node (zlib only), no network and no native deps.
// Usage: node scripts/generate-icons.mjs
import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'public');

const BG = [0x0b, 0x5c, 0x6b];
const FISH = [0xf4, 0xfb, 0xfb];
const LENS = [0xff, 0xd1, 0x66];

const CRC_TABLE = new Uint32Array(256).map((_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
function crc32(buf) {
  let c = 0xffffffff;
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
function png(width, height, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (width * 4 + 1)] = 0;
    rgba.copy(raw, y * (width * 4 + 1) + 1, y * width * 4, (y + 1) * width * 4);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

// Shapes in the 64x64 logo space. Each returns true when (x, y) is inside.
const inRoundRect = (x, y, r) => {
  const cx = Math.min(Math.max(x, r), 64 - r);
  const cy = Math.min(Math.max(y, r), 64 - r);
  return x >= 0 && y >= 0 && x <= 64 && y <= 64 && (x - cx) ** 2 + (y - cy) ** 2 <= r * r;
};
const inFishBody = (x, y) => ((x - 29) / 17) ** 2 + ((y - 30) / 10) ** 2 <= 1;
// Triangle (12,30), (6,23), (6,37), matching the SVG tail path.
const inTail = (x, y) => x >= 6 && x <= 12 && Math.abs(y - 30) <= (7 * (12 - x)) / 6;
const inEye = (x, y) => (x - 22) ** 2 + (y - 28) ** 2 <= 4;
const inRing = (x, y) => {
  const d = Math.hypot(x - 40, y - 36);
  return d >= 8.5 && d <= 13.5;
};
const inLensFill = (x, y) => Math.hypot(x - 40, y - 36) < 8.5;
const inHandle = (x, y) => {
  // Segment (48,44)-(57,53), radius 3.
  const t = Math.max(0, Math.min(1, ((x - 48) * 9 + (y - 44) * 9) / 162));
  return Math.hypot(x - (48 + 9 * t), y - (44 + 9 * t)) <= 3;
};

/** Colour of logo point (x, y) in 0..64 space, or null for transparent. */
function logoColor(x, y, rounded) {
  if (rounded && !inRoundRect(x, y, 14)) return null;
  if (inRing(x, y) || inHandle(x, y)) return LENS;
  if (inEye(x, y)) return BG;
  if (inFishBody(x, y) || inTail(x, y)) return inLensFill(x, y) ? mix(FISH, LENS, 0.12) : FISH;
  return BG;
}
function mix(a, b, t) {
  return a.map((v, i) => Math.round(v * (1 - t) + b[i] * t));
}

/**
 * Renders a canvas. `place` maps canvas pixel -> logo space or null (background).
 * 4x4 supersampling for anti-aliasing.
 */
function render(width, height, place, background) {
  const buf = Buffer.alloc(width * height * 4);
  const S = 4;
  for (let py = 0; py < height; py++) {
    for (let px = 0; px < width; px++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < S; sy++) {
        for (let sx = 0; sx < S; sx++) {
          const p = place(px + (sx + 0.5) / S, py + (sy + 0.5) / S);
          const c = p ? logoColor(p[0], p[1], p[2]) : null;
          const col = c ?? background;
          if (col) {
            r += col[0]; g += col[1]; b += col[2]; a += 255;
          }
        }
      }
      const n = S * S;
      const i = (py * width + px) * 4;
      if (a > 0) {
        const cov = a / 255;
        buf[i] = Math.round(r / cov);
        buf[i + 1] = Math.round(g / cov);
        buf[i + 2] = Math.round(b / cov);
      }
      buf[i + 3] = Math.round(a / n);
    }
  }
  return buf;
}

function icon(size, rounded) {
  const k = 64 / size;
  return png(size, size, render(size, size, (x, y) => [x * k, y * k, rounded], null));
}

const files = {
  'favicon-32.png': icon(32, true),
  'apple-touch-icon.png': icon(180, false),
  'icon-192.png': icon(192, false),
  'icon-512.png': icon(512, false),
};

// Open Graph image: 1200x630, logo centred on the brand colour. No text, so it
// stays language-neutral.
{
  const W = 1200, H = 630, L = 420;
  const ox = (W - L) / 2, oy = (H - L) / 2;
  files['og-image.png'] = png(
    W,
    H,
    render(W, H, (x, y) => (x >= ox && x < ox + L && y >= oy && y < oy + L ? [((x - ox) / L) * 64, ((y - oy) / L) * 64, false] : null), BG),
  );
}

for (const [name, data] of Object.entries(files)) {
  writeFileSync(join(out, name), data);
  console.log(`${name}: ${data.length} bytes`);
}
