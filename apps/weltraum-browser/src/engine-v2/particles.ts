import { Vector3 } from "three";
import { cellMeters, type Changes } from "./protocol";
import type { View } from "./renderer";

interface Particle {
  position: Vector3;
  velocity: Vector3;
  size: number;
  step: number;
}

export function createParticles(canvas: HTMLCanvasElement) {
  const context = canvas.getContext("2d")!;
  const particles: Particle[] = [];
  const lifetimeSteps = 36;
  const point = new Vector3();
  let drawn = false;

  function add({ particlePositions, particleVelocities, particleCellCounts }: Changes, step: number) {
    for (const [index, cells] of particleCellCounts.entries()) {
      particles.push({
        position: new Vector3().fromArray(particlePositions, index * 3),
        velocity: new Vector3().fromArray(particleVelocities, index * 3),
        size: Math.cbrt(cells) * cellMeters, step,
      });
    }
  }

  function render(view: View, step: number) {
    if (!drawn && !particles.length) return;
    const width = canvas.clientWidth, height = canvas.clientHeight;
    const pixelRatio = window.devicePixelRatio;
    const pixelsWide = Math.round(width * pixelRatio), pixelsHigh = Math.round(height * pixelRatio);
    if (canvas.width !== pixelsWide) canvas.width = pixelsWide;
    if (canvas.height !== pixelsHigh) canvas.height = pixelsHigh;
    context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
    context.clearRect(0, 0, width, height);
    context.fillStyle = "#b78455";
    drawn = false;
    let remaining = 0;
    for (const particle of particles) {
      const age = step - particle.step;
      if (age >= lifetimeSteps) continue;
      particles[remaining++] = particle;
      const seconds = age / 60;
      point.copy(particle.position).addScaledVector(particle.velocity, seconds).sub(view.eye);
      point.y -= 4.905 * seconds * seconds;
      const depth = point.dot(view.forward);
      if (depth <= 0.08) continue;
      const scale = height / (2 * view.tangent * depth);
      const size = particle.size * scale;
      const x = width / 2 + point.dot(view.right) * scale;
      const y = height / 2 - point.dot(view.up) * scale;
      context.globalAlpha = 1 - age / lifetimeSteps;
      context.fillRect(x - size / 2, y - size / 2, size, size);
      drawn = true;
    }
    particles.length = remaining;
  }
  return { add, render };
}
