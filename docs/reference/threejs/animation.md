# Three.js Animation

Targets r186. See [index.md](index.md).

## Timer (always use instead of Clock)

```javascript
const timer = new THREE.Timer();
timer.connect(document); // pauses delta while tab is hidden

function animate() {
  timer.update();                      // FIRST — fixes getDelta/getElapsed for this frame
  const delta = timer.getDelta();      // seconds since last frame
  const elapsed = timer.getElapsed();  // total seconds
  renderer.render(scene, camera);
}
renderer.setAnimationLoop(animate);
```

## Procedural motion

```javascript
function animate() {
  timer.update();
  const t = timer.getElapsed();
  mesh.rotation.y += timer.getDelta();              // frame-rate-independent spin
  mesh.position.y = Math.sin(t * 2) * 0.25;        // sinusoidal bob
  mesh.scale.setScalar(THREE.MathUtils.damp(mesh.scale.x, 1, 4, timer.getDelta())); // exponential approach
}
```

## AnimationMixer and keyframe clips

```javascript
// Build a clip
const posTrack = new THREE.VectorKeyframeTrack(".position", [0, 1, 2], [0,0,0, 0,2,0, 0,0,0]);
posTrack.setInterpolation(THREE.InterpolateSmooth); // Linear (default) | Smooth | Discrete
const rotTrack = new THREE.QuaternionKeyframeTrack(".quaternion", [0, 1],
  [0,0,0,1, ...new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0,1,0), Math.PI).toArray()]);
const clip = new THREE.AnimationClip("fly", 2, [posTrack, rotTrack]);

// Play it
const mixer = new THREE.AnimationMixer(mesh);
const action = mixer.clipAction(clip);
action.play();
// action.setLoop(THREE.LoopOnce, 1); action.clampWhenFinished = true;
// action.timeScale = -1; // play backward

// In the loop
mixer.update(timer.getDelta());
```

## Track name syntax

`.position` — root position  
`.position[y]` — one component  
`.quaternion` — rotation (not Euler)  
`.material.opacity` — material property (requires `transparent: true`)  
`.morphTargetInfluences[smile]` — morph target by name  
`BoneName.position` — named descendant (e.g., a bone)

## Track types

| Track | Value size | Note |
|---|---|---|
| `VectorKeyframeTrack` | 3 | position, scale |
| `QuaternionKeyframeTrack` | 4 | rotation (not Euler) |
| `NumberKeyframeTrack` | 1 | opacity, morph target |
| `ColorKeyframeTrack` | 3 | material color |
| `BooleanKeyframeTrack` | 1 | visible — always discrete |

## Crossfade

```javascript
idle.crossFadeTo(walk, 0.4, false); // fade idle out, walk in over 0.4 s
// Or one-sided:
walk.reset().fadeIn(0.4).play();
idle.fadeOut(0.4);
```

## glTF animations

```javascript
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
const gltf = await new GLTFLoader().loadAsync("model.glb");
scene.add(gltf.scene);
const mixer = new THREE.AnimationMixer(gltf.scene);
const clip = THREE.AnimationClip.findByName(gltf.animations, "Walk");
if (clip) mixer.clipAction(clip).play();
// mixer.update(timer.getDelta()) in the loop
```

## Morph targets

```javascript
mesh.morphTargetInfluences[0] = 0.5;
const idx = mesh.morphTargetDictionary["smile"];
if (idx !== undefined) mesh.morphTargetInfluences[idx] = 1;

// Keyframed morph
new THREE.NumberKeyframeTrack(".morphTargetInfluences[smile]", [0, 0.5, 1], [0, 1, 0]);
```

## GPU animation (TSL / WebGPU)

```javascript
import { time, oscSine, positionLocal, normalLocal, mix, color } from "three/tsl";

// time and oscSine update automatically every frame — no JS needed
material.positionNode = positionLocal.add(normalLocal.mul(oscSine().mul(0.1)));
material.colorNode = mix(color(0x003344), color(0x66ddff), oscSine(time.mul(0.5)));
```

Build on `positionLocal` (carries skinning, morphs, instancing), never `positionGeometry`.

## Common mistakes

- Call `timer.update()` once per frame **before** `getDelta()`.
- Call `mixer.update()` after `timer.update()`, before `renderer.render()`.
- Procedural bone overrides must come **after** `mixer.update()` — update() overwrites them.
- Use `NumberKeyframeTrack` for morph targets, not `StringKeyframeTrack`.
- Clone skinned models with `SkeletonUtils.clone()`, not `model.clone()`.
