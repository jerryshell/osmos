import { Application, Container, Graphics, Sprite, Texture } from "pixi.js";

export type Snapshot = {
  count: number;
  ids: Uint32Array;
  xs: Float32Array;
  ys: Float32Array;
  energy: Float32Array;
  size: Float32Array;
  hue: Float32Array;
  bondCount: number;
  bondA: Uint32Array;
  bondB: Uint32Array;
  flash: Uint8Array;
  feedCount: number;
  feeds: Float32Array;
};

/** 256 级能量场调色板，从近黑到冷白。 */
const PALETTE_STOPS: Array<[number, [number, number, number]]> = [
  [0.0, [3, 7, 9]],
  [0.1, [5, 16, 20]],
  [0.25, [6, 32, 36]],
  [0.45, [8, 52, 54]],
  [0.65, [12, 82, 76]],
  [0.85, [24, 128, 110]],
  [0.95, [52, 180, 146]],
  [1.0, [110, 230, 190]],
];

const PALETTE = buildPalette();
const TINT_HUES = 48;
const TINT_LEVELS = 6;
const TINTS = buildTints();
const TEXTURE_SIZE = 64;

export class EcologyView {
  private app: Application;
  private fieldSprite: Sprite;
  private fieldTexture: Texture;
  private fieldContext: CanvasRenderingContext2D;
  private fieldImage: ImageData;
  private particleLayer: Container;
  private bondLayer: Graphics;
  private flashLayer: Graphics;
  private feedLayer: Graphics;
  private sprites: Sprite[] = [];
  private glowTexture: Texture;
  private ring: Graphics;
  private scale = 1;
  private offsetX = 0;
  private offsetY = 0;
  private host: HTMLElement;

  private constructor(
    app: Application,
    host: HTMLElement,
    fieldSide: number,
    glowTexture: Texture,
  ) {
    this.app = app;
    this.host = host;
    this.glowTexture = glowTexture;

    const canvas = document.createElement("canvas");
    canvas.width = fieldSide;
    canvas.height = fieldSide;
    const context = canvas.getContext("2d", { willReadFrequently: false });
    if (!context) throw new Error("2D context unavailable");
    this.fieldContext = context;
    this.fieldImage = context.createImageData(fieldSide, fieldSide);
    this.fieldTexture = Texture.from(canvas);
    this.fieldTexture.source.scaleMode = "linear";
    this.fieldSprite = new Sprite(this.fieldTexture);
    this.fieldSprite.alpha = 0.78;

    this.particleLayer = new Container();
    this.particleLayer.blendMode = "add";
    this.bondLayer = new Graphics();
    this.flashLayer = new Graphics();
    this.feedLayer = new Graphics();
    this.ring = new Graphics();
    this.ring.visible = false;

    app.stage.addChild(
      this.fieldSprite,
      this.particleLayer,
      this.bondLayer,
      this.feedLayer,
      this.flashLayer,
      this.ring,
    );
    this.layout();
  }

  static async create(
    canvas: HTMLCanvasElement,
    host: HTMLElement,
    fieldSide: number,
  ): Promise<EcologyView> {
    const app = new Application();
    await app.init({
      canvas,
      resizeTo: host,
      background: "#03070a",
      antialias: false,
      preference: "webgl",
      resolution: Math.min(window.devicePixelRatio || 1, 2),
      autoDensity: true,
    });
    const glow = createGlowTexture();
    return new EcologyView(app, host, fieldSide, glow);
  }

  update(field: Uint8Array, snapshot: Snapshot): void {
    this.layout();
    this.updateField(field);
    this.updateBonds(snapshot);
    this.updateFlashes(snapshot);
    this.updateFeeds(snapshot);
    this.updateParticles(snapshot);
  }

  private layout(): void {
    const screen = this.app.renderer.screen;
    const size = Math.min(screen.width, screen.height) * 0.98;
    this.scale = size;
    this.offsetX = (screen.width - size) / 2;
    this.offsetY = (screen.height - size) / 2;
    this.fieldSprite.position.set(this.offsetX, this.offsetY);
    this.fieldSprite.setSize(size, size);
  }

  private updateField(field: Uint8Array): void {
    const data = this.fieldImage.data;
    const count = Math.min(field.length, data.length / 4);
    for (let index = 0; index < count; index += 1) {
      const paletteIndex = field[index] * 3;
      const offset = index * 4;
      data[offset] = PALETTE[paletteIndex];
      data[offset + 1] = PALETTE[paletteIndex + 1];
      data[offset + 2] = PALETTE[paletteIndex + 2];
      data[offset + 3] = 255;
    }
    this.fieldContext.putImageData(this.fieldImage, 0, 0);
    this.fieldTexture.source.update();
  }

  private updateBonds(snapshot: Snapshot): void {
    const { bondCount, bondA, bondB, xs, ys } = snapshot;
    this.bondLayer.clear();
    if (bondCount === 0) return;
    for (let index = 0; index < bondCount; index += 1) {
      const a = bondA[index];
      const b = bondB[index];
      const ax = this.offsetX + xs[a] * this.scale;
      const ay = this.offsetY + ys[a] * this.scale;
      const dx = wrap(xs[b] - xs[a]) * this.scale;
      const dy = wrap(ys[b] - ys[a]) * this.scale;
      this.bondLayer.moveTo(ax, ay);
      this.bondLayer.lineTo(ax + dx, ay + dy);
    }
    this.bondLayer.stroke({ width: 1.3, color: 0x9bfbe0, alpha: 0.3 });
  }

  private updateFlashes(snapshot: Snapshot): void {
    const { count, xs, ys, size, flash } = snapshot;
    this.flashLayer.clear();
    for (let index = 0; index < count; index += 1) {
      const value = flash[index];
      if (value === 0) continue;
      const x = this.offsetX + xs[index] * this.scale;
      const y = this.offsetY + ys[index] * this.scale;
      const radius = Math.max(4, size[index] * this.scale * 2.6);
      this.flashLayer.circle(x, y, radius);
      this.flashLayer.stroke({
        width: 1.2,
        color: 0xfff3b0,
        alpha: Math.min(0.6, value / 20),
      });
    }
  }

  private updateFeeds(snapshot: Snapshot): void {
    const { feedCount, feeds } = snapshot;
    this.feedLayer.clear();
    for (let index = 0; index < feedCount; index += 5) {
      const ax = this.offsetX + feeds[index] * this.scale;
      const ay = this.offsetY + feeds[index + 1] * this.scale;
      const dx = wrap(feeds[index + 2] - feeds[index]) * this.scale;
      const dy = wrap(feeds[index + 3] - feeds[index + 1]) * this.scale;
      const life = feeds[index + 4];
      this.feedLayer.moveTo(ax, ay);
      this.feedLayer.lineTo(ax + dx, ay + dy);
      this.feedLayer.stroke({ width: 1.6, color: 0xffd479, alpha: 0.65 * life });
    }
  }

  private updateParticles(snapshot: Snapshot): void {
    const { count, xs, ys, energy, size, hue, ids } = snapshot;
    this.ensureSprites(count);
    const scale = this.scale;
    const baseX = this.offsetX;
    const baseY = this.offsetY;

    for (let index = 0; index < count; index += 1) {
      const sprite = this.sprites[index];
      const radius = Math.max(1.8, size[index] * scale * 1.7);
      sprite.visible = true;
      sprite.x = baseX + xs[index] * scale;
      sprite.y = baseY + ys[index] * scale;
      sprite.scale.set((radius * 5) / TEXTURE_SIZE);
      sprite.tint = tintFor(hue[index], energy[index]);
      sprite.alpha = 0.7 + 0.25 * Math.min(energy[index] / 2.4, 1);
      sprite.zIndex = radius;
    }
    for (let index = count; index < this.sprites.length; index += 1) {
      this.sprites[index].visible = false;
    }
    void ids;
  }

  private ensureSprites(count: number): void {
    while (this.sprites.length < count) {
      const sprite = new Sprite(this.glowTexture);
      sprite.anchor.set(0.5);
      sprite.blendMode = "normal";
      this.particleLayer.addChild(sprite);
      this.sprites.push(sprite);
    }
  }

  /** 把屏幕坐标转换成世界坐标。 */
  toWorld(clientX: number, clientY: number): { x: number; y: number } {
    const rect = this.app.canvas.getBoundingClientRect();
    const x = (clientX - rect.left - this.offsetX) / this.scale;
    const y = (clientY - rect.top - this.offsetY) / this.scale;
    return { x, y };
  }

  select(snapshot: Snapshot, id: number | null): void {
    if (id === null) {
      this.ring.visible = false;
      return;
    }
    const index = Array.prototype.indexOf.call(snapshot.ids, id);
    if (index < 0) {
      this.ring.visible = false;
      return;
    }
    const radius = Math.max(4, snapshot.size[index] * this.scale * 2.4);
    this.ring.visible = true;
    this.ring.clear();
    this.ring.circle(0, 0, radius).stroke({ width: 1.5, color: 0x9ff7e0, alpha: 0.9 });
    this.ring.position.set(
      this.offsetX + snapshot.xs[index] * this.scale,
      this.offsetY + snapshot.ys[index] * this.scale,
    );
  }

  destroy(): void {
    this.app.destroy(true, { children: true });
    this.glowTexture.destroy(true);
    void this.host;
  }
}

function wrap(value: number): number {
  if (value > 0.5) return value - 1;
  if (value < -0.5) return value + 1;
  return value;
}

function createGlowTexture(): Texture {
  const canvas = document.createElement("canvas");
  canvas.width = TEXTURE_SIZE;
  canvas.height = TEXTURE_SIZE;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("2D context unavailable");
  const center = TEXTURE_SIZE / 2;
  const gradient = context.createRadialGradient(center, center, 0, center, center, center);
  gradient.addColorStop(0, "rgba(255,255,255,1)");
  gradient.addColorStop(0.3, "rgba(255,255,255,1)");
  gradient.addColorStop(0.42, "rgba(255,255,255,0.62)");
  gradient.addColorStop(0.58, "rgba(255,255,255,0.16)");
  gradient.addColorStop(1, "rgba(255,255,255,0)");
  context.fillStyle = gradient;
  context.fillRect(0, 0, TEXTURE_SIZE, TEXTURE_SIZE);
  const texture = Texture.from(canvas);
  texture.source.scaleMode = "linear";
  return texture;
}

function tintFor(hue: number, energy: number): number {
  const hueIndex = Math.min(TINT_HUES - 1, Math.max(0, Math.floor(hue * TINT_HUES)));
  const level = Math.min(
    TINT_LEVELS - 1,
    Math.max(0, Math.floor(Math.min(energy / 2.6, 1) * TINT_LEVELS)),
  );
  return TINTS[hueIndex * TINT_LEVELS + level];
}

function buildTints(): number[] {
  const tints: number[] = [];
  for (let hueIndex = 0; hueIndex < TINT_HUES; hueIndex += 1) {
    for (let level = 0; level < TINT_LEVELS; level += 1) {
      const lightness = 0.42 + (level / (TINT_LEVELS - 1)) * 0.3;
      const [r, g, b] = hslToRgb(hueIndex / TINT_HUES, 0.72, lightness);
      tints.push((r << 16) | (g << 8) | b);
    }
  }
  return tints;
}

function buildPalette(): Uint8Array {
  const palette = new Uint8Array(256 * 3);
  for (let index = 0; index < 256; index += 1) {
    const value = index / 255;
    let lower = PALETTE_STOPS[0];
    let upper = PALETTE_STOPS[PALETTE_STOPS.length - 1];
    for (let stop = 0; stop < PALETTE_STOPS.length - 1; stop += 1) {
      if (value >= PALETTE_STOPS[stop][0] && value <= PALETTE_STOPS[stop + 1][0]) {
        lower = PALETTE_STOPS[stop];
        upper = PALETTE_STOPS[stop + 1];
        break;
      }
    }
    const span = Math.max(1e-5, upper[0] - lower[0]);
    const mix = Math.min(1, Math.max(0, (value - lower[0]) / span));
    palette[index * 3] = Math.round(lower[1][0] + (upper[1][0] - lower[1][0]) * mix);
    palette[index * 3 + 1] = Math.round(lower[1][1] + (upper[1][1] - lower[1][1]) * mix);
    palette[index * 3 + 2] = Math.round(lower[1][2] + (upper[1][2] - lower[1][2]) * mix);
  }
  return palette;
}

function hslToRgb(h: number, s: number, l: number): [number, number, number] {
  const hue = ((h % 1) + 1) % 1;
  const a = s * Math.min(l, 1 - l);
  const channel = (n: number) => {
    const k = (n + hue * 12) % 12;
    return l - a * Math.max(-1, Math.min(k - 3, Math.min(9 - k, 1)));
  };
  return [Math.round(channel(0) * 255), Math.round(channel(8) * 255), Math.round(channel(4) * 255)];
}
