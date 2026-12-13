# Three.js Post-Processing

Targets r186. See [index.md](index.md).

## EffectComposer chain (WebGL)

```javascript
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";

const composer = new EffectComposer(renderer);
composer.addPass(new RenderPass(scene, camera)); // must be first
// ... add effect passes ...
composer.addPass(new OutputPass()); // ALWAYS last: applies tone mapping + sRGB conversion

// In the loop: composer.render() instead of renderer.render()
// On resize: composer.setSize(w, h)
```

Pass order: `RenderPass` → effects (linear space) → `SMAAPass` → `OutputPass` → `FXAAPass` (sRGB, only if needed).

## Available passes

```javascript
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { BokehPass } from "three/addons/postprocessing/BokehPass.js";
import { SSAOPass } from "three/addons/postprocessing/SSAOPass.js";
import { OutlinePass } from "three/addons/postprocessing/OutlinePass.js";
import { FilmPass } from "three/addons/postprocessing/FilmPass.js";
import { GlitchPass } from "three/addons/postprocessing/GlitchPass.js";
import { HalftonePass } from "three/addons/postprocessing/HalftonePass.js";
import { RenderPixelatedPass } from "three/addons/postprocessing/RenderPixelatedPass.js";
import { ShaderPass } from "three/addons/postprocessing/ShaderPass.js";
import { VignetteShader } from "three/addons/shaders/VignetteShader.js";
import { SMAAPass } from "three/addons/postprocessing/SMAAPass.js";

// Bloom — strength, radius, threshold are live
new UnrealBloomPass(new THREE.Vector2(w, h), 1.5, 0.4, 0.85)

// Depth of field
new BokehPass(scene, camera, { focus: 10, aperture: 0.025, maxblur: 0.01 })

// SSAO — must follow RenderPass
new SSAOPass(scene, camera, w, h) // .kernelRadius, .minDistance, .maxDistance

// Outline
const outline = new OutlinePass(new THREE.Vector2(w, h), scene, camera);
outline.selectedObjects = [mesh];
outline.edgeStrength = 3;
outline.visibleEdgeColor.set(0xffffff);

// Film grain
new FilmPass(0.35, false) // intensity, grayscale

// Glitch
new GlitchPass() // .goWild = true for every frame

// Halftone
new HalftonePass({ shape: 1, radius: 4, scatter: 0, greyscale: false })
// shape: 1 dot, 2 ellipse, 3 line, 4 square, 5 diamond

// Pixelate (replaces RenderPass)
new RenderPixelatedPass(6, scene, camera)

// Vignette
const vignette = new ShaderPass(VignetteShader);
vignette.uniforms.offset.value = 1.0;
vignette.uniforms.darkness.value = 1.0;

// SMAA (before OutputPass)
new SMAAPass()
```

## Custom screen-space pass

```javascript
const MyShader = {
  uniforms: { tDiffuse: { value: null }, time: { value: 0 } },
  vertexShader: `varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`,
  fragmentShader: `
    uniform sampler2D tDiffuse; uniform float time; varying vec2 vUv;
    void main() {
      vec2 uv = vUv;
      uv.x += sin(uv.y * 10.0 + time) * 0.01;
      gl_FragColor = texture2D(tDiffuse, uv);
    }
  `,
};
const pass = new ShaderPass(MyShader);
// In the loop: pass.uniforms.time.value = timer.getElapsed();
```

`tDiffuse` receives the previous pass output automatically.

## RenderPipeline (WebGPU)

```javascript
import * as THREE from "three/webgpu";
import { pass } from "three/tsl";
import { bloom } from "three/addons/tsl/display/BloomNode.js";
import { dof } from "three/addons/tsl/display/DepthOfFieldNode.js";
import { fxaa } from "three/addons/tsl/display/FXAANode.js";
import { renderOutput } from "three/tsl";

const renderPipeline = new THREE.RenderPipeline(renderer); // renamed from PostProcessing in r183
const scenePass = pass(scene, camera);
const sceneColor = scenePass.getTextureNode("output");

// Bloom — returns only glow; add to scene color
renderPipeline.outputNode = sceneColor.add(bloom(sceneColor, 1.5, 0.4, 0.85));

// DOF — returns final image; do not add scene color again
renderPipeline.outputNode = dof(sceneColor, scenePass.getViewZNode(), 4.5, 1.2, 2.5);

// FXAA — needs sRGB input; disable auto output transform
renderPipeline.outputColorTransform = false;
renderPipeline.outputNode = fxaa(renderOutput(sceneColor));
renderPipeline.needsUpdate = true; // after changing outputNode post first frame

// Custom TSL effect
import { screenUV, sin, time, vec2 } from "three/tsl";
const offset = vec2(sin(screenUV.y.mul(10).add(time)).mul(0.01), 0);
renderPipeline.outputNode = sceneColor.sample(screenUV.add(offset));

// In the loop: renderPipeline.render() instead of renderer.render()
```

Effect nodes live in `three/addons/tsl/display/`; `pass`, `mrt`, `renderOutput` come from `three/tsl`.

## Common mistakes

- Missing `OutputPass` → tone mapping and sRGB conversion are skipped.
- `FXAAPass` before `OutputPass` → needs sRGB input, must come after.
- `SMAAPass` after `OutputPass` → needs linear input, must come before.
- `setEffects([bloomPass])` requires `outputBufferType: THREE.HalfFloatType` on the renderer.
- `bloom(sceneColor)` alone → returns only glow; `sceneColor.add(bloom(...))` to also draw the scene.
- `renderPipeline` renamed from `PostProcessing` in r183.
