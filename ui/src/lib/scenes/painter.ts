import type { Palette } from '../types';
import { sceneSource } from './catalog';
import { sceneColors, seedVector } from './colors';
import { fragmentSource, PLAIN_GLSL, VERTEX } from './prelude';
import { CYCLE, wrapAlpha } from './time';

const UNIFORMS = ['uRes', 'uTime', 'uDark', 'uPointer', 'uSeed', 'uColors'] as const;
type UniformName = (typeof UNIFORMS)[number];

export interface SceneProgram {
  program: WebGLProgram;
  at: Record<UniformName, WebGLUniformLocation | null>;
}

interface Build { program: WebGLProgram; shaders: WebGLShader[] }

const LINK_POLL_MS = 12;

/** Compiles scenes and draws them into one WebGL2 context. */
export class ScenePainter {
  private parallel: { COMPLETION_STATUS_KHR: number } | null;

  private constructor(readonly canvas: HTMLCanvasElement, readonly gl: WebGL2RenderingContext) {
    this.parallel = gl.getExtension('KHR_parallel_shader_compile');
    gl.bindVertexArray(gl.createVertexArray());
    gl.blendFunc(gl.CONSTANT_ALPHA, gl.ONE_MINUS_CONSTANT_ALPHA);
  }

  /** Returns null when WebGL2 is missing. */
  static create(canvas: HTMLCanvasElement): ScenePainter | null {
    const gl = canvas.getContext('webgl2', {
      alpha: false, antialias: false, depth: false, stencil: false,
      // Fades draw the new picture over the kept old one, see fadeStep().
      preserveDrawingBuffer: true,
      powerPreference: 'low-power',
    });
    return gl ? new ScenePainter(canvas, gl) : null;
  }

  get lost(): boolean {
    return this.gl.isContextLost();
  }

  /** Compiles without blocking where the driver can. Falls back to a plain picture on errors. */
  async compile(scene: string): Promise<SceneProgram | null> {
    const built = await this.build(sceneSource(scene).glsl);
    if (built || this.lost) return built;
    return this.build(PLAIN_GLSL);
  }

  private async build(glsl: string): Promise<SceneProgram | null> {
    const { gl } = this;
    const job = this.start(fragmentSource(glsl));
    if (!job) return null;
    if (this.parallel) {
      while (!gl.isContextLost() && !gl.getProgramParameter(job.program, this.parallel.COMPLETION_STATUS_KHR)) {
        await new Promise((done) => setTimeout(done, LINK_POLL_MS));
      }
    }
    if (gl.isContextLost()) return null;
    const linked = gl.getProgramParameter(job.program, gl.LINK_STATUS) as boolean;
    if (!linked) console.error('Scene shader failed', gl.getProgramInfoLog(job.program), ...job.shaders.map((s) => gl.getShaderInfoLog(s)));
    for (const shader of job.shaders) gl.deleteShader(shader);
    if (!linked) {
      gl.deleteProgram(job.program);
      return null;
    }
    const at = Object.fromEntries(UNIFORMS.map((name) => [name, gl.getUniformLocation(job.program, name)])) as SceneProgram['at'];
    return { program: job.program, at };
  }

  private start(fragment: string): Build | null {
    const { gl } = this;
    const program = gl.createProgram();
    const shaders = ([[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]] as const).map(([type, source]) => {
      const shader = gl.createShader(type);
      if (!shader) return null;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
      return shader;
    });
    // createShader returns null only when the context was lost.
    if (shaders.some((s) => s === null)) return null;
    gl.linkProgram(program);
    return { program, shaders: shaders as WebGLShader[] };
  }

  /** Binds a program with the values that stay the same between frames. */
  use(scene: SceneProgram, palette: Palette, seed: number): void {
    const { gl } = this;
    gl.useProgram(scene.program);
    gl.uniform3fv(scene.at.uColors, sceneColors(palette));
    gl.uniform4fv(scene.at.uSeed, seedVector(seed));
    gl.uniform1f(scene.at.uDark, palette.scheme === 'dark' ? 1 : 0);
    gl.uniform2f(scene.at.uPointer, 0, 0);
  }

  resize(width: number, height: number): boolean {
    if (this.canvas.width === width && this.canvas.height === height) return false;
    this.canvas.width = width;
    this.canvas.height = height;
    return true;
  }

  /**
   * Draws the bound program over the current picture. `time` is the value of sceneTime().
   * Shortly before it wraps, the next cycle is drawn on top and fades in.
   */
  drawAt(scene: SceneProgram, time: number, speed: number, alpha = 1): void {
    const { gl, canvas } = this;
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(scene.at.uRes, canvas.width, canvas.height);
    this.pass(scene, time * speed, alpha);
    const next = speed > 0 ? wrapAlpha(time) : 0;
    if (next > 0) this.pass(scene, (time - CYCLE) * speed, next * alpha);
  }

  private pass(scene: SceneProgram, shaderTime: number, alpha: number): void {
    const { gl } = this;
    gl.uniform1f(scene.at.uTime, shaderTime);
    if (alpha < 1) {
      gl.enable(gl.BLEND);
      gl.blendColor(0, 0, 0, alpha);
    } else gl.disable(gl.BLEND);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /** Frees the GPU memory at once instead of waiting for the garbage collector. */
  release(): void {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
