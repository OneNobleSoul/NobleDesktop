import type { EffectKind } from '../types';
import { Bubbles } from './systems/bubbles';
import { Dust } from './systems/dust';
import { Embers } from './systems/embers';
import { Fireflies } from './systems/fireflies';
import { confetti, leaves, sakura } from './systems/flutter';
import { Fog } from './systems/fog';
import { Matrix } from './systems/matrix';
import { Rain } from './systems/rain';
import { ShootingStars } from './systems/shootingStars';
import { Snow } from './systems/snow';
import type { ParticleSystem } from './stage';

export function createSystem(kind: EffectKind, color: string): ParticleSystem | undefined {
  switch (kind) {
    case 'none': return undefined;
    case 'rain': return new Rain(color);
    case 'snow': return new Snow();
    case 'fog': return new Fog(color);
    case 'fireflies': return new Fireflies(color);
    case 'sakura': return sakura(color);
    case 'leaves': return leaves();
    case 'stars': return new ShootingStars(color);
    case 'embers': return new Embers();
    case 'bubbles': return new Bubbles(color);
    case 'confetti': return confetti(color);
    case 'dust': return new Dust(color);
    case 'matrix': return new Matrix(color);
  }
}
