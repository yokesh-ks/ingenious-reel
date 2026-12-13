# Three.js Shaders

Targets r186. See [index.md](index.md).

## ShaderMaterial (WebGL only)

Three.js always compiles as GLSL ES 3.00 — `texture()`, `dFdx`, `textureLod` work without flags. `texture2D`, `attribute`, `varying`, `gl_FragColor` are `#define` aliases so most ES 1.00 shaders compile unchanged.

```javascript
const mat = new THREE.ShaderMaterial({
  uniforms: {
    time:  { value: 0 },
    color: { value: new THREE.Color(0x0066ff) }, // hex → linear
    map:   { value: texture },
  },
  vertexShader: /* glsl */ `
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
    }
  `,
  fragmentShader: /* glsl */ `
    uniform float time;
    uniform vec3 color;
    uniform sampler2D map;
    varying vec2 vUv;
    void main() {
      gl_FragColor = vec4(color * texture(map, vUv).rgb, 1.0);
      #include <tonemapping_fragment>   // applies renderer.toneMapping
      #include <colorspace_fragment>    // encodes to SRGBColorSpace
    }
  `,
});
// In the loop: mat.uniforms.time.value = timer.getElapsed();
```

Always end fragment shaders with both includes — without them mid-tones render too dark.

## Declared automatically in ShaderMaterial

Uniforms: `modelMatrix`, `modelViewMatrix`, `projectionMatrix`, `viewMatrix`, `normalMatrix`, `cameraPosition`  
Attributes: `position`, `normal`, `uv`, `instanceMatrix` (InstancedMesh), `color` (vertexColors)  
Not declared: `uv1`–`uv3`, `tangent` — add `attribute vec2 uv1;` yourself.

Never put `modelViewMatrix`, `projectionMatrix` etc. in `uniforms` — the renderer overwrites them.

## Common patterns

### Vertex displacement

```glsl
// vertex
uniform float time; uniform float amplitude;
void main() {
  vec3 pos = position;
  pos.z += sin(pos.x * 5.0 + time) * amplitude;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(pos, 1.0);
}
// mesh needs subdivisions: new THREE.PlaneGeometry(2, 2, 64, 64)
```

### Fresnel rim (world space)

```glsl
// vertex
varying vec3 vWorldNormal; varying vec3 vWorldPos;
void main() {
  vWorldNormal = normalize(mat3(modelMatrix) * normal);
  vWorldPos = (modelMatrix * vec4(position, 1.0)).xyz;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
// fragment
float fresnel = pow(1.0 - max(dot(normalize(cameraPosition - vWorldPos), vWorldNormal), 0.0), 3.0);
gl_FragColor = vec4(mix(innerColor, rimColor, fresnel), 1.0);
```

### Dissolve

```glsl
uniform float progress; uniform sampler2D noiseMap; varying vec2 vUv;
void main() {
  float n = texture(noiseMap, vUv).r;
  if (n < progress) discard;
  float edge = smoothstep(progress, progress + 0.1, n);
  gl_FragColor = vec4(mix(vec3(1.0, 0.5, 0.0), vec3(0.5), edge), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}
```

## Extending built-in materials (onBeforeCompile)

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
// In loop: if (mat.userData.shader) mat.userData.shader.uniforms.time.value = timer.getElapsed();
```

Key injection points:
- Vertex: `#include <begin_vertex>` (declares `transformed`), `#include <project_vertex>` (sets `gl_Position`)
- Fragment: `#include <color_fragment>` (after map), `#include <opaque_fragment>` (before tone mapping)

## TSL node materials (WebGPU)

```javascript
import * as THREE from "three/webgpu";
import { Fn, color, mix, sin, time, uv, texture, uniform, positionLocal, normalLocal, varying } from "three/tsl";

// Unlit animated color
const mat = new THREE.MeshBasicNodeMaterial();
mat.colorNode = mix(color(0x003344), color(0x66ddff), sin(uv().x.mul(20).add(time)).mul(0.5).add(0.5));

// Lit displacement
const lit = new THREE.MeshStandardNodeMaterial({ flatShading: true });
lit.positionNode = positionLocal.add(normalLocal.mul(sin(positionLocal.y.mul(4).add(time))).mul(0.2));

// Updatable uniform
const amp = uniform(0.5);
mat.colorNode = vec3(abs(mx_fractal_noise_float(uv().mul(10).add(time.mul(0.2)))).mul(amp));
// amp.value = 1.0; to update from JS

// Reusable logic as Fn
const heightFade = Fn(([y]) => mix(color(0x003344), color(0x88eeff), sin(y.mul(3)).mul(0.5).add(0.5)));
const vY = varying(positionWorld.y, "vY");
mat.colorNode = heightFade(vY);

// Dissolve as TSL
const progress = uniform(0);
mat.colorNode = Fn(() => {
  const n = texture(noiseMap, uv()).r;
  n.lessThan(progress).discard();
  return mix(color(1, 0.5, 0), color(0.5, 0.5, 0.5), smoothstep(progress, progress.add(0.1), n));
})();
```

Build on `positionLocal` for displacement — it carries skinning, morphs, instancing. `positionGeometry` is raw rest-pose only.

## Debugging

```javascript
// WebGL — custom error handler
renderer.debug.onShaderError = (gl, prog, vs, fs) => {
  console.error(gl.getProgramInfoLog(prog));
  for (const s of [vs, fs]) {
    const log = gl.getShaderInfoLog(s);
    if (log) console.error(log, gl.getShaderSource(s));
  }
};

// WebGPU
const { vertexShader, fragmentShader } = await renderer.debug.getShaderAsync(scene, camera, mesh);
```

Visual debug: `gl_FragColor = vec4(vUv, 0.0, 1.0);` for UVs, `vec4(vNormal * 0.5 + 0.5, 1.0)` for normals.

## Common mistakes

- Missing `#include <tonemapping_fragment>` / `#include <colorspace_fragment>` → mid-tones too dark.
- `glslVersion: THREE.GLSL3` removes the `gl_FragColor` alias — leave it unset.
- `ShaderMaterial` under WebGPURenderer logs "not compatible" — use `MeshBasicNodeMaterial` + TSL.
- `import { time } from "three/nodes"` → `import { time } from "three/tsl"` (`three/nodes` does not exist).
- `glslFn` / `wgslFn` are backend-specific — use `Fn` for portable TSL.
