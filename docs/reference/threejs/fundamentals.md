# Three.js Fundamentals

Targets r186. See [index.md](index.md).

## Renderer

```javascript
const renderer = new THREE.WebGLRenderer({
  antialias: true,
  alpha: true,          // transparent canvas
  stencil: true,        // needed for stencil effects
  preserveDrawingBuffer: true, // for screenshots
  powerPreference: "high-performance",
});
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2)); // cap fill rate on HiDPI
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.toneMapping = THREE.ACESFilmicToneMapping; // AgXToneMapping, NeutralToneMapping
renderer.toneMappingExposure = 1.0;
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFShadowMap; // already soft; PCFSoftShadowMap is deprecated
```

## Scene

```javascript
const scene = new THREE.Scene();
scene.background = new THREE.Color(0x111318);
scene.fog = new THREE.Fog(0x111318, 1, 100);       // linear
scene.fog = new THREE.FogExp2(0x111318, 0.02);      // exponential
```

`scene.environment` lights PBR materials; `scene.environmentIntensity` scales it.

## Cameras

```javascript
// Perspective
new THREE.PerspectiveCamera(fov, aspect, near, far);

// Orthographic — frustumHeight in world units
const h = 10, a = window.innerWidth / window.innerHeight;
new THREE.OrthographicCamera(-h*a/2, h*a/2, h/2, -h/2, 0.1, 1000);
```

Call `camera.updateProjectionMatrix()` after changing `fov`, `aspect`, `near`, or `far`.

## Timer

```javascript
const timer = new THREE.Timer();
timer.connect(document); // pauses delta while tab is hidden

function animate() {
  timer.update();                    // must be first in the loop
  const delta = timer.getDelta();    // seconds since last frame
  const elapsed = timer.getElapsed(); // total seconds
  renderer.render(scene, camera);
}
renderer.setAnimationLoop(animate);
```

`THREE.Clock` is deprecated in r183. Use `Timer`.

## Object3D (transform)

```javascript
obj.position.set(1, 2, 3);
obj.rotation.set(0, Math.PI / 4, 0);         // Euler, radians
obj.quaternion.setFromAxisAngle(axis, angle); // kept in sync
obj.scale.set(2, 2, 2);
obj.getWorldPosition(new THREE.Vector3());
obj.add(child);     // keeps child's local transform
obj.attach(child);  // keeps child's world transform
obj.layers.enable(1); // add layer; never use set() — it removes layer 0
obj.traverse((d) => { if (d.isMesh) d.castShadow = true; });
```

## Math

```javascript
// Vector3
a.add(b); a.sub(b); a.multiplyScalar(k); a.normalize(); a.lerp(b, t);
a.dot(b); a.cross(b); a.distanceTo(b); a.applyMatrix4(m);

// Color
new THREE.Color(0xff0000);
color.setRGB(1, 128/255, 0, THREE.SRGBColorSpace);
color.setHSL(h, s, l);
color.lerp(target, t);

// MathUtils
THREE.MathUtils.clamp(v, min, max);
THREE.MathUtils.lerp(a, b, t);
THREE.MathUtils.damp(current, target, lambda, delta); // exponential approach
THREE.MathUtils.degToRad(90);
THREE.MathUtils.smoothstep(x, 0, 1);
```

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
renderer.forceContextLoss(); // also release the WebGL context
```

## Import map (no bundler)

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

For WebGPU add `three/webgpu` and `three/tsl` entries.
