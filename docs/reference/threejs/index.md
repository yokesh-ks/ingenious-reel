# Three.js Reference

Source: [CloudAI-X/threejs-skills](https://github.com/CloudAI-X/threejs-skills) (MIT)  
Target: three.js r186 · WebGLRenderer (examples use `three`) and WebGPURenderer (examples use `three/webgpu`)

## Topics

| File | Covers |
|---|---|
| [fundamentals.md](fundamentals.md) | Scene, cameras, renderer, transform math, cleanup |
| [materials.md](materials.md) | Material types, PBR, unlit, toon, glass, shader, TSL |
| [lighting.md](lighting.md) | Light types, units, shadows, IBL, environment maps |
| [animation.md](animation.md) | Timer, procedural motion, AnimationMixer, keyframe clips |
| [postprocessing.md](postprocessing.md) | EffectComposer pass chain, bloom, DOF, SSAO, custom passes |
| [shaders.md](shaders.md) | ShaderMaterial, GLSL patterns, onBeforeCompile, TSL |

## Project skill

`.agents/skills/threejs-render/SKILL.md` consolidates the render pipeline into one skill. Use it when setting up a Three.js scene from a `config.json` description.

## Key rules (r186)

- Use `THREE.Timer` (not `THREE.Clock`, deprecated r183). Call `timer.update()` once per frame before `getDelta()`.
- Use `renderer.setAnimationLoop()`, not `requestAnimationFrame`.
- `PointLight`/`SpotLight` intensity is candela — typical values 80–1000.
- Color textures need `texture.colorSpace = THREE.SRGBColorSpace`.
- `EffectComposer` chains must end with `OutputPass`.
- `ShaderMaterial` fragment shaders must end with `#include <tonemapping_fragment>` and `#include <colorspace_fragment>`.
- Under WebGPURenderer use node materials + TSL (`three/webgpu`, `three/tsl`); `ShaderMaterial` is WebGL-only.
