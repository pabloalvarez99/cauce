import { contour, interval } from "./contours.ts";
import type { Scene } from "./scene.ts";

/** Draws the chart: relief in fine lines, water as the only mass of colour. */
export class Chart {
  private relief = document.createElement("canvas");
  private water = document.createElement("canvas");
  private image: ImageData;
  private scene: Scene;
  private terrain: Float32Array;
  private canvas: HTMLCanvasElement;

  private hatch = document.createElement("canvas");
  private observed: Uint8Array | null;

  constructor(canvas: HTMLCanvasElement, scene: Scene, terrain: Float32Array, observed: Uint8Array | null) {
    this.observed = observed;
    this.canvas = canvas;
    this.scene = scene;
    this.terrain = terrain;
    const { nx, ny } = scene.grid;
    this.water.width = nx;
    this.water.height = ny;
    this.image = new ImageData(nx, ny);
    this.resize();
  }

  /** Redraws the relief for the current size and colour scheme. */
  resize(): void {
    const { nx, ny } = this.scene.grid;
    const ratio = Math.min(devicePixelRatio || 1, 2);
    const width = Math.round(this.canvas.clientWidth * ratio) || nx;
    const height = Math.round((width * ny) / nx);
    this.canvas.width = this.relief.width = width;
    this.canvas.height = this.relief.height = height;

    const style = getComputedStyle(this.canvas);
    const g = this.relief.getContext("2d")!;
    g.clearRect(0, 0, width, height);
    g.strokeStyle = style.getPropertyValue("--line");
    let lo = Infinity;
    let hi = -Infinity;
    for (const z of this.terrain) {
      lo = Math.min(lo, z);
      hi = Math.max(hi, z);
    }
    const step = interval(hi - lo, 32);
    const s = width / nx;
    for (let level = Math.ceil(lo / step) * step; level < hi; level += step) {
      g.lineWidth = (level % (step * 5) === 0 ? 1.3 : 0.6) * ratio;
      const p = contour(this.terrain, nx, ny, level);
      g.beginPath();
      for (let i = 0; i < p.length; i += 4) {
        g.moveTo((p[i]! + 0.5) * s, (p[i + 1]! + 0.5) * s);
        g.lineTo((p[i + 2]! + 0.5) * s, (p[i + 3]! + 0.5) * s);
      }
      g.stroke();
    }
    // The coastline, where the terrain has sea.
    g.lineWidth = 2 * ratio;
    g.strokeStyle = style.getPropertyValue("--ink");
    const coast = contour(this.terrain, nx, ny, 0.05);
    g.beginPath();
    for (let i = 0; i < coast.length; i += 4) {
      g.moveTo((coast[i]! + 0.5) * s, (coast[i + 1]! + 0.5) * s);
      g.lineTo((coast[i + 2]! + 0.5) * s, (coast[i + 3]! + 0.5) * s);
    }
    g.stroke();
    // Graduated border: a tick every 500 m, longer every kilometre.
    const tick = (500 / this.scene.grid.cell_m) * s;
    g.lineWidth = ratio;
    g.beginPath();
    for (let i = 1; i * tick < Math.max(width, height); i++) {
      const length = (i % 2 ? 4 : 8) * ratio;
      for (const edge of [0, height]) {
        g.moveTo(i * tick, edge);
        g.lineTo(i * tick, edge ? edge - length : length);
      }
      for (const edge of [0, width]) {
        g.moveTo(edge, i * tick);
        g.lineTo(edge ? edge - length : length, i * tick);
      }
    }
    g.stroke();
    this.drawUnseen(width, ratio, style.getPropertyValue("--soft"));
    this.drawHatch(width, height, ratio, style.getPropertyValue("--ink"));
  }

  /** A light stipple over the cells the satellite could not judge (255). */
  private drawUnseen(width: number, ratio: number, ink: string): void {
    if (!this.observed) return;
    const { nx, ny } = this.scene.grid;
    const s = width / nx;
    const gap = 5 * ratio;
    const g = this.relief.getContext("2d")!;
    g.fillStyle = ink;
    for (let y = gap / 2; y < ny * s; y += gap) {
      for (let x = gap / 2; x < width; x += gap) {
        if (this.observed[Math.floor(y / s) * nx + Math.floor(x / s)] === 255) g.fillRect(x, y, ratio, ratio);
      }
    }
  }

  /** Diagonal ink lines over the observed cells, kept in their own layer. */
  private drawHatch(width: number, height: number, ratio: number, ink: string): void {
    this.hatch.width = width;
    this.hatch.height = height;
    if (!this.observed) return;
    const { nx, ny } = this.scene.grid;
    const mask = document.createElement("canvas");
    mask.width = nx;
    mask.height = ny;
    const image = new ImageData(nx, ny);
    this.observed.forEach((v, i) => {
      if (v === 1) image.data[4 * i + 3] = 255;
    });
    mask.getContext("2d")!.putImageData(image, 0, 0);
    const g = this.hatch.getContext("2d")!;
    g.strokeStyle = ink;
    g.lineWidth = ratio;
    g.beginPath();
    for (let x = -height; x < width; x += 4 * ratio) {
      g.moveTo(x, height);
      g.lineTo(x + height, 0);
    }
    g.stroke();
    g.globalCompositeOperation = "destination-in";
    g.imageSmoothingEnabled = false;
    g.drawImage(mask, 0, 0, width, height);
  }

  draw(classes: Uint8Array | undefined, showObserved: boolean, sea: string): void {
    const style = getComputedStyle(this.canvas);
    const rgb = [1, 2, 3].map((k) => {
      const hex = style.getPropertyValue(`--water-${k}`).trim();
      return [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
    });
    const data = this.image.data;
    data.fill(0);
    classes?.forEach((c, i) => {
      if (c) data.set([...rgb[c - 1]!, 255], 4 * i);
    });
    this.water.getContext("2d")!.putImageData(this.image, 0, 0);

    const g = this.canvas.getContext("2d")!;
    const { width, height } = this.canvas;
    g.clearRect(0, 0, width, height);
    g.drawImage(this.water, 0, 0, width, height);
    g.drawImage(this.relief, 0, 0);
    if (showObserved) g.drawImage(this.hatch, 0, 0);

    const s = width / this.scene.grid.nx;
    const size = Math.max(12, Math.round(width / 30));
    g.font = `600 ${size}px ${style.getPropertyValue("--sans")}`;
    g.lineJoin = "round";
    // Name the sea where the western edge is under it.
    const { nx, ny } = this.scene.grid;
    for (let row = Math.floor(ny * 0.75); row > 0; row--) {
      if (this.terrain[row * nx + Math.floor(nx / 25)]! <= 0) {
        g.fillStyle = style.getPropertyValue("--soft");
        g.textAlign = "left";
        g.fillText(sea, size / 2, row * s);
        break;
      }
    }
    for (const { name, col, row } of this.scene.places) {
      const x = (col + 0.5) * s;
      const y = (row + 0.5) * s;
      g.lineWidth = size / 3;
      g.strokeStyle = style.getPropertyValue("--paper");
      g.fillStyle = style.getPropertyValue("--ink");
      g.beginPath();
      g.arc(x, y, size / 4, 0, 2 * Math.PI);
      g.stroke();
      g.fill();
      const left = x + size / 2 + g.measureText(name).width > width;
      g.textAlign = left ? "right" : "left";
      const tx = left ? x - size / 2 : x + size / 2;
      g.strokeText(name, tx, y - size / 3);
      g.fillText(name, tx, y - size / 3);
    }
  }
}
