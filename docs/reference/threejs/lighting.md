# Three.js Lighting

Targets r186. See [index.md](index.md).

## Light types

| Light | Shadows | Intensity unit | Notes |
|---|---|---|---|
| `AmbientLight` | No | multiplier | Flat fill from all directions |
| `HemisphereLight` | No | multiplier | Sky color from above, ground from below |
| `DirectionalLight` | Yes | multiplier | Parallel rays (sun); no falloff |
| `SunLight` (addon) | Yes, cascaded | multiplier | Auto-fits shadow frustum to view |
| `PointLight` | Yes (6 faces) | candela | Inverse-square falloff; typical 80–1000 |
| `SpotLight` | Yes | candela | Cone; inverse-square; typical 80–1000 |
| `RectAreaLight` | No | nits | Only PBR materials; needs LTC textures |

`physicallyCorrectLights` no longer exists — physical units are always on.

## Common setups

```javascript
// Ambient fill
scene.add(new THREE.AmbientLight(0x404040, 0.5));

// Hemisphere (sky + ground bounce)
scene.add(new THREE.HemisphereLight(0x87ceeb, 0x8b6f47, 0.6));

// Directional (sun-like)
const sun = new THREE.DirectionalLight(0xffffff, 3);
sun.position.set(5, 10, 5);
sun.castShadow = true;
scene.add(sun);

// Three-point
const key  = new THREE.DirectionalLight(0xffffff, 2); key.position.set(5, 6, 4);
const fill = new THREE.DirectionalLight(0xffffff, 0.5); fill.position.set(-5, 3, 5);
const rim  = new THREE.DirectionalLight(0xffffff, 1); rim.position.set(-4, 5, -6);
scene.add(key, fill, rim);

// Point / Spot
const bulb = new THREE.PointLight(0xffdcb0, 100, 20, 2); // color, candela, range, decay
const lamp = new THREE.SpotLight(0xffffff, 250, 30, Math.PI / 6, 0.4, 2);
```

## Shadows

```javascript
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFShadowMap; // soft; PCFSoftShadowMap is deprecated

light.castShadow = true;
mesh.castShadow = true;
floor.receiveShadow = true;

// Tune directional shadow
const sc = sun.shadow.camera;
sc.left = sc.bottom = -10; sc.right = sc.top = 10;
sc.near = 0.5; sc.far = 50;
sc.updateProjectionMatrix();
sun.shadow.mapSize.set(2048, 2048);
sun.shadow.normalBias = 0.02;  // fixes acne on angled surfaces
sun.shadow.bias = -0.0001;
sun.shadow.intensity = 0.7;    // 1 = full darkness, 0 = invisible
```

Static scenes: `light.shadow.autoUpdate = false; light.shadow.needsUpdate = true;` — set `needsUpdate` again when geometry moves.

## HDR environment (IBL)

```javascript
import { HDRLoader } from "three/addons/loaders/HDRLoader.js";

const hdr = await new HDRLoader().loadAsync("sunset.hdr");
hdr.mapping = THREE.EquirectangularReflectionMapping; // required
scene.environment = hdr;    // lights PBR materials
scene.background = hdr;     // optional: draw as skybox
scene.environmentIntensity = 1;
scene.environmentRotation.set(0, Math.PI / 4, 0);
scene.backgroundBlurriness = 0;
```

Both renderers prefilter equirect environments — no manual PMREM needed. Keep `PMREMGenerator` only for `fromScene()`.

## Animating lights

```javascript
function animate() {
  timer.update();
  const t = timer.getElapsed();
  lamp.position.set(Math.cos(t) * 4, 3, Math.sin(t) * 4);
  lamp.intensity = 100 + Math.sin(t * 2) * 30;
  renderer.render(scene, camera);
}
```

## Performance

- Adding/removing a light recompiles all lit materials. Toggle via `.intensity`, not add/remove.
- Each shadow-casting light adds depth passes (6 per point light). Disable `castShadow` where not needed.
- Keep directional shadow frustums tight, or use `SunLight` (auto-fit).
