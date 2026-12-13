---
name: threejs-render
description: "Three.js render pipeline for animation reproduction: scene, camera, renderer, materials, lighting, the animation system, and post-processing effects, on WebGL or with WebGPU/TSL. Use when building or rebuilding an animation from a scene config, wiring up an effect chain, or setting up a render-to-file pipeline."
---

# Three.js Render Pipeline

Targets three.js r186. Use this skill when translating a `config.json` scene description into a rendered animation.

## Quick Start — Full Pipeline

```javascript
import * as THREE from "three";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.0;
document.body.appendChild(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x111318);

const camera = new THREE.PerspectiveCamera(75, window.innerWidth / window.innerHeight, 0.1, 1000);
camera.position.set(0, 1.5, 5);

// Lighting
const dirLight = new THREE.DirectionalLight(0xffffff, 3);
dirLight.position.set(5, 10, 5);
dirLight.castShadow = true;
scene.add(dirLight);
scene.add(new THREE.AmbientLight(0xffffff, 0.4));

// Post-processing: RenderPass → effects → OutputPass (always last)
const composer = new EffectComposer(renderer);
composer.addPass(new RenderPass(scene, camera));
composer.addPass(new OutputPass());

const timer = new THREE.Timer();
timer.connect(document);

function animate() {
  timer.update();
  // mixer.update(timer.getDelta()); — add when using AnimationMixer
  composer.render(); // replaces renderer.render()
}

renderer.setAnimationLoop(animate);

window.addEventListener("resize", () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
  composer.setSize(window.innerWidth, window.innerHeight);
});
```

Import map (no bundler):

```html
<script type="importmap">
{
  "imports": {
    "three": "https://cdn.jsdelivr.net/npm/three@0.186.0/build/three.module.js",
    "three/addons/": "https://cdn.jsdelivr.net/npm/three@0.186.0/examples/jsm/"
  }
}
</script>
```

---

## Scene and Renderer

```javascript
scene.fog = new THREE.Fog(0x111318, 10, 100);       // linear fog
scene.fog = new THREE.FogExp2(0x111318, 0.02);       // exponential

renderer.toneMapping = THREE.ACESFilmicToneMapping;  // also AgXToneMapping, NeutralToneMapping
renderer.toneMappingExposure = 1.0;
// renderer.outputColorSpace is SRGBColorSpace by default — leave it
```

---

## Cameras

```javascript
// Perspective (default)
const camera = new THREE.PerspectiveCamera(fov, aspect, near, far);
camera.updateProjectionMatrix(); // required after changing fov/aspect/near/far

// Orthographic — flat layout, UI, 2D effects
const aspect = window.innerWidth / window.innerHeight;
const h = 10;
const camera = new THREE.OrthographicCamera(-h * aspect / 2, h * aspect / 2, h / 2, -h / 2, 0.1, 1000);
```

---

## Materials

| Material | Use case |
|---|---|
| `MeshBasicMaterial` | Unlit — solid color, wireframe, UI overlays |
| `MeshStandardMaterial` | PBR metal/rough — most assets |
| `MeshPhysicalMaterial` | PBR + clearcoat, glass, fabric, iridescence |
| `MeshToonMaterial` | Cel shading |
| `ShaderMaterial` | Custom GLSL (WebGL only) |
| `MeshBasicNodeMaterial` | Unlit TSL (WebGPU) |
| `MeshStandardNodeMaterial` | Lit TSL (WebGPU) |

```javascript
// PBR — the standard choice
const mat = new THREE.MeshStandardMaterial({
  color: 0x3a86ff,
  roughness: 0.4,
  metalness: 0.1,
  emissive: 0x000000,
  emissiveIntensity: 1,
  transparent: false,
  opacity: 1,
});
// Color textures need colorSpace = THREE.SRGBColorSpace

// Glass
const glass = new THREE.MeshPhysicalMaterial({
  color: 0xffffff, metalness: 0, roughness: 0,
  transmission: 1, thickness: 0.5, ior: 1.5,
});

// Cel shading
const steps = new Uint8Array([120, 200]);
const gradientMap = new THREE.DataTexture(steps, 2, 1, THREE.RedFormat);
gradientMap.minFilter = gradientMap.magFilter = THREE.NearestFilter;
gradientMap.needsUpdate = true;
const toon = new THREE.MeshToonMaterial({ color: 0x00ff00, gradientMap });
```

Runtime changes: mutate uniform values freely (`.color.set()`, `.roughness = 0.8`). Set `material.needsUpdate = true` after toggling `transparent`, `side`, `blending`, `flatShading`, or adding/removing a texture slot.

---

## Lighting

```javascript
// Ambient fill
scene.add(new THREE.AmbientLight(0x404040, 0.5));
scene.add(new THREE.HemisphereLight(0x87ceeb, 0x8b6f47, 0.6)); // sky / ground

// Directional (sun-like, no falloff)
const dirLight = new THREE.DirectionalLight(0xffffff, 3);
dirLight.position.set(5, 10, 5);
dirLight.castShadow = true;
dirLight.shadow.mapSize.set(2048, 2048);
dirLight.shadow.normalBias = 0.02;
scene.add(dirLight);

// Point / Spot — intensity in candela (physically based); typical values 80–1000
const bulb = new THREE.PointLight(0xffdcb0, 100, 20, 2); // color, candela, range, decay
bulb.position.set(0, 4, 0);

// Three-point setup
const key  = new THREE.DirectionalLight(0xffffff, 2); key.position.set(5, 6, 4);
const fill = new THREE.DirectionalLight(0xffffff, 0.5); fill.position.set(-5, 3, 5);
const rim  = new THREE.DirectionalLight(0xffffff, 1); rim.position.set(-4, 5, -6);
scene.add(key, fill, rim);

// HDR environment (lights + reflections on PBR materials)
import { HDRLoader } from "three/addons/loaders/HDRLoader.js";
const hdr = await new HDRLoader().loadAsync("env.hdr");
hdr.mapping = THREE.EquirectangularReflectionMapping;
scene.environment = hdr;
scene.environmentIntensity = 1;
```

---

## Animation System

### Timer (always use instead of Clock)

```javascript
const timer = new THREE.Timer();
timer.connect(document); // pauses delta while tab is hidden
// In the loop: timer.update() FIRST, then timer.getDelta() / timer.getElapsed()
```

### Procedural motion

```javascript
function animate() {
  timer.update();
  const t = timer.getElapsed();
  mesh.rotation.y += timer.getDelta();
  mesh.position.y = Math.sin(t * 2) * 0.25;
  renderer.render(scene, camera);
}
```

### Keyframe clips (AnimationMixer)

```javascript
// Build a clip manually
const track = new THREE.VectorKeyframeTrack(".position", [0, 1, 2], [0,0,0, 0,2,0, 0,0,0]);
track.setInterpolation(THREE.InterpolateSmooth);
const clip = new THREE.AnimationClip("bounce", 2, [track]);

const mixer = new THREE.AnimationMixer(mesh);
const action = mixer.clipAction(clip);
action.play();

// In the loop:
mixer.update(timer.getDelta());

// Crossfade between two actions
idle.crossFadeTo(walk, 0.4, false);
```

Track name syntax: `.position`, `.rotation[y]`, `.material.opacity`, `.morphTargetInfluences[smile]`, `BoneName.position`.

Supported track types: `VectorKeyframeTrack` (vec3), `QuaternionKeyframeTrack` (rotation), `NumberKeyframeTrack` (scalar), `ColorKeyframeTrack`, `BooleanKeyframeTrack`.

### glTF animations

```javascript
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
const gltf = await new GLTFLoader().loadAsync("model.glb");
scene.add(gltf.scene);
const mixer = new THREE.AnimationMixer(gltf.scene);
const clip = THREE.AnimationClip.findByName(gltf.animations, "Walk");
if (clip) mixer.clipAction(clip).play();
```

### TSL animation (WebGPU)

```javascript
import { time, oscSine, positionLocal } from "three/tsl";
// time and oscSine update every frame with no JS:
material.positionNode = positionLocal.add(normalLocal.mul(oscSine().mul(0.1)));
material.colorNode = mix(color(0x003344), color(0x66ddff), oscSine(time.mul(0.5)));
```

---

## Post-Processing

### EffectComposer chain (WebGL)

Pass order: `RenderPass` → linear-space effects → `SMAAPass` → `OutputPass` → `FXAAPass` (sRGB, only if needed).

```javascript
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { BokehPass } from "three/addons/postprocessing/BokehPass.js";
import { SSAOPass } from "three/addons/postprocessing/SSAOPass.js";
import { FilmPass } from "three/addons/postprocessing/FilmPass.js";
import { ShaderPass } from "three/addons/postprocessing/ShaderPass.js";
import { VignetteShader } from "three/addons/shaders/VignetteShader.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

const composer = new EffectComposer(renderer);
composer.addPass(new RenderPass(scene, camera));

// Bloom
const bloom = new UnrealBloomPass(new THREE.Vector2(window.innerWidth, window.innerHeight), 1.5, 0.4, 0.85);
// bloom.strength / .radius / .threshold are live
composer.addPass(bloom);

// Depth of field
const dof = new BokehPass(scene, camera, { focus: 10, aperture: 0.025, maxblur: 0.01 });
composer.addPass(dof);

// SSAO
const ssao = new SSAOPass(scene, camera, window.innerWidth, window.innerHeight);
ssao.kernelRadius = 16;
composer.addPass(ssao);

// Film grain
composer.addPass(new FilmPass(0.35, false));

// Vignette
const vignette = new ShaderPass(VignetteShader);
vignette.uniforms.offset.value = 1.0;
vignette.uniforms.darkness.value = 1.0;
composer.addPass(vignette);

composer.addPass(new OutputPass()); // ALWAYS last (applies tone mapping + sRGB)
```

Custom screen-space pass:

```javascript
const WaveShader = {
  uniforms: { tDiffuse: { value: null }, time: { value: 0 }, intensity: { value: 1.0 } },
  vertexShader: `varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`,
  fragmentShader: `
    uniform sampler2D tDiffuse; uniform float time; uniform float intensity; varying vec2 vUv;
    void main() {
      vec2 uv = vUv;
      uv.x += sin(uv.y * 10.0 + time) * 0.01 * intensity;
      gl_FragColor = texture2D(tDiffuse, uv);
    }
  `,
};
const wavePass = new ShaderPass(WaveShader);
// wavePass.uniforms.time.value = timer.getElapsed(); in the loop
```

### RenderPipeline (WebGPU)

```javascript
import * as THREE from "three/webgpu";
import { pass } from "three/tsl";
import { bloom } from "three/addons/tsl/display/BloomNode.js";
import { dof } from "three/addons/tsl/display/DepthOfFieldNode.js";

const renderer = new THREE.WebGPURenderer({ antialias: true });
await renderer.init();

const renderPipeline = new THREE.RenderPipeline(renderer);
const scenePass = pass(scene, camera);
const sceneColor = scenePass.getTextureNode("output");

// Bloom: add glow to the scene color
renderPipeline.outputNode = sceneColor.add(bloom(sceneColor, 1.5, 0.4, 0.85));

// In the loop: renderPipeline.render() instead of renderer.render()
```

---

## Shaders (WebGL)

```javascript
const material = new THREE.ShaderMaterial({
  uniforms: { time: { value: 0 }, color: { value: new THREE.Color(0x0066ff) } },
  vertexShader: `
    varying vec2 vUv;
    void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }
  `,
  fragmentShader: `
    uniform float time; uniform vec3 color; varying vec2 vUv;
    void main() {
      float wave = sin(vUv.x * 10.0 + time * 2.0) * 0.5 + 0.5;
      gl_FragColor = vec4(color * wave, 1.0);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
    }
  `,
});
// Always end fragment shaders with the two includes — without them mid-tones render too dark
```

Extending a built-in material:

```javascript
const mat = new THREE.MeshStandardMaterial({ color: 0x00ff00 });
mat.onBeforeCompile = (shader) => {
  shader.uniforms.time = { value: 0 };
  mat.userData.shader = shader;
  shader.vertexShader = "uniform float time;\n" + shader.vertexShader;
  shader.vertexShader = shader.vertexShader.replace(
    "#include <begin_vertex>",
    `#include <begin_vertex>
    transformed.y += sin(position.x * 10.0 + time) * 0.1;`,
  );
};
// In the loop: if (mat.userData.shader) mat.userData.shader.uniforms.time.value = timer.getElapsed();
```

---

## Cleanup

```javascript
scene.remove(mesh);
mesh.geometry.dispose();
const mats = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
for (const m of mats) {
  for (const v of Object.values(m)) { if (v?.isTexture) v.dispose(); }
  m.dispose();
}
mesh.dispose();
renderer.setAnimationLoop(null);
renderer.dispose();
```

---

## Common Mistakes

- Use `THREE.Timer` + `timer.connect(document)`, not `THREE.Clock` (deprecated r183).
- Always call `timer.update()` once per frame **before** `getDelta()` / `getElapsed()`.
- Always end `EffectComposer` chains with `OutputPass` — skipping it drops tone mapping.
- `PointLight`/`SpotLight` intensity is candela: use 100–1000, not 1.
- `renderer.physicallyCorrectLights` no longer exists — physical units are always on.
- `renderer.shadowMap.type = THREE.PCFSoftShadowMap` → use `PCFShadowMap` (soft already).
- Color textures need `texture.colorSpace = THREE.SRGBColorSpace` or they look washed out.
- `scene.environmentIntensity` dims `scene.environment`; `material.envMapIntensity` dims only `material.envMap`.
- `mesh.layers.set(1)` removes the mesh from layer 0 (where camera and lights live) — use `mesh.layers.enable(1)`.
- Dispose geometry, material, and textures separately — `mesh.dispose()` frees only per-object renderer state.

## See Also

- `docs/reference/threejs/` — per-topic reference cards for this project
- Source skills: `threejs-fundamentals`, `threejs-lighting`, `threejs-materials`, `threejs-shaders`, `threejs-postprocessing`, `threejs-animation` from CloudAI-X/threejs-skills (MIT)
