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

  constructor(canvas: HTMLCanvasElement, scene: Scene, terrain: Float32Array) {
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
  }

  draw(classes: Uint8Array | undefined): void {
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

    const s = width / this.scene.grid.nx;
    const size = Math.max(12, Math.round(width / 30));
    g.font = `italic ${size}px ${style.getPropertyValue("--serif")}`;
    g.lineJoin = "round";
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
