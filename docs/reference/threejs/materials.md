# Three.js Materials

Targets r186. See [index.md](index.md).

## Choosing a material

| Material | Lighting | Use case |
|---|---|---|
| `MeshBasicMaterial` | None | Unlit color, wireframes, UI overlays |
| `MeshLambertMaterial` | Diffuse | Matte surfaces (cheaper than Standard) |
| `MeshPhongMaterial` | Diffuse + specular | Shiny plastic, legacy assets |
| `MeshStandardMaterial` | PBR metal/rough | Most 3D assets, default choice |
| `MeshPhysicalMaterial` | PBR + extras | Glass, fabric, clearcoat, iridescence |
| `MeshToonMaterial` | Toon steps | Cel shading |
| `MeshMatcapMaterial` | Baked | Lit look without lights |
| `ShaderMaterial` | Custom GLSL | WebGL only |
| `MeshBasicNodeMaterial` | None | Unlit TSL (WebGPU) |
| `MeshStandardNodeMaterial` | PBR TSL | Lit TSL (WebGPU) |

Color data textures (`map`, `emissiveMap`, etc.) need `texture.colorSpace = THREE.SRGBColorSpace`. Scalar maps (normal, roughness, ao) keep the default.

## MeshStandardMaterial (PBR)

```javascript
const mat = new THREE.MeshStandardMaterial({
  color: 0xffffff,     // multiplied with map
  roughness: 1.0,      // 0 = mirror, 1 = fully diffuse; scaled by roughnessMap (green)
  metalness: 1.0,      // 0 = dielectric, 1 = metal; scaled by metalnessMap (blue)
  map: colorTexture,
  normalMap: normalTexture,     // normalScale: Vector2
  aoMap: ormTexture,            // aoMapIntensity
  emissive: 0x000000,
  emissiveIntensity: 1,
  envMap: null,                 // or use scene.environment
});
```

## MeshPhysicalMaterial

Extends Standard with:

```javascript
new THREE.MeshPhysicalMaterial({
  clearcoat: 1.0, clearcoatRoughness: 0.1,          // car paint / lacquer
  transmission: 1.0, thickness: 0.5, ior: 1.5,       // glass / water
  sheen: 1.0, sheenColor: 0xffffff, sheenRoughness: 0.5, // velvet / fabric
  iridescence: 1.0, iridescenceIOR: 1.3,              // soap bubbles
  anisotropy: 1.0,                                    // brushed metal
});
```

## MeshToonMaterial

```javascript
const steps = new Uint8Array([120, 200]);
const gradientMap = new THREE.DataTexture(steps, 2, 1, THREE.RedFormat);
gradientMap.minFilter = gradientMap.magFilter = THREE.NearestFilter;
gradientMap.needsUpdate = true;
new THREE.MeshToonMaterial({ color: 0x00ff00, gradientMap });
```

## Common properties

```javascript
material.transparent = true; // required for opacity < 1
material.opacity = 0.5;
material.alphaTest = 0.5;    // discard fragments below this alpha (stays in opaque pass)
material.side = THREE.DoubleSide;
material.depthWrite = false; // for transparent overlays
material.blending = THREE.AdditiveBlending;
material.toneMapped = false; // exact colors (UI / emissive overlays)
```

Set `material.needsUpdate = true` after changing `transparent`, `side`, `blending`, `flatShading`, `vertexColors`, or adding/removing a texture slot.

## Runtime changes

```javascript
mesh.material.color.set(0xff0000); // no recompile
mesh.material.roughness = 0.8;
const clone = mesh.material.clone(); // shares textures
mesh.material.dispose(); // frees GPU programs; textures need their own .dispose()
```

## Environment maps

```javascript
// scene.environment lights all PBR materials in the scene
import { HDRLoader } from "three/addons/loaders/HDRLoader.js";
const hdr = await new HDRLoader().loadAsync("env.hdr");
hdr.mapping = THREE.EquirectangularReflectionMapping; // required
scene.environment = hdr;
scene.environmentIntensity = 1;    // scene-wide dimmer
// material.envMapIntensity scales only material.envMap, not scene.environment
```

## WebGPU node materials

```javascript
import * as THREE from "three/webgpu";
import { texture, mix, color, float, time, sin, uv } from "three/tsl";

const lit = new THREE.MeshStandardNodeMaterial();
lit.colorNode = texture(colorMap);
lit.roughnessNode = float(0.2);

const unlit = new THREE.MeshBasicNodeMaterial();
unlit.colorNode = mix(color(0x003344), color(0x66ddff), sin(time).mul(0.5).add(0.5));
```

Node materials come from `three/webgpu`; TSL functions from `three/tsl`.
