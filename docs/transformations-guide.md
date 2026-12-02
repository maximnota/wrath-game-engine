# Adding Transformations to WRATH

A plan for adding the LearnOpenGL "Transformations" chapter to this engine, using **glam** for the math. It names the files and functions to change but includes no code.

---

## 0. Where the engine is now

- `shaders/vert_shader.glsl` sends `pos` straight through to `gl_Position`, so every vertex is already in clip space.
- `ShaderProgram` in `src/helper_funcs.rs` already has `uniform_location`. You'll use it to find the matrix uniform.
- `Object` holds a VAO, the shader and the texture. `draw` binds them and calls `glDrawElements`, but nothing says *where* the object is.
- `glam` is already listed in `Cargo.toml`, but no code uses it yet.

The goal is to give each object a matrix that moves, rotates and scales it, send that matrix to the GPU before each draw, and have the vertex shader multiply every vertex by it.

---

## 1. Understand the math first (the part glam handles for you)

The chapter spends most of its length on vectors and matrices. You only need a few ideas from it:

1. **A 4×4 matrix can hold translation, rotation and scale all at once.** The 4th component (`w = 1.0` for positions) is what lets a matrix *move* a point and not just rotate or scale it. This is why the shader turns `pos` into a `vec4` with `1.0` at the end.
2. **Multiplication order matters, and you read it right to left.** In `T * R * S * vertex`, the vertex is scaled first, then rotated, then translated. Scale → Rotate → Translate is almost always what you want. If you translate before rotating, the object orbits the origin and doesn't spin in place. The tutorial's exercise shows exactly this.
3. **Angles are in radians.** glam's rotation functions take radians. Convert with `to_radians()` if you think in degrees.
4. **Rotations in 2D happen around the Z axis.** Your quad lies flat in the XY plane, so spinning it on screen means rotating around Z.

glam has a constructor for each piece (translation, rotation from a quaternion or angle, scale). It also has one constructor that combines all three in the correct S → R → T order. Prefer that one: it saves you from getting the order wrong.

---

## 2. Vertex shader: accept a matrix

In `shaders/vert_shader.glsl`:

- Declare a new `uniform` of type `mat4`. Give it a name you'll reuse on the Rust side, like `transform` (later `model`).
- Change the `gl_Position` line so the matrix multiplies the position. The matrix goes on the **left** and the `vec4(pos, 1.0)` on the right.
- Leave the color and texture-coordinate outputs alone.

**Warning:** if you declare the uniform but don't use it in the shader's output, the GLSL compiler deletes it. Looking up its location then returns -1, and the result looks like "my uniform does nothing."

---

## 3. ShaderProgram: a way to upload a matrix

You can already *find* a uniform. Now you need to *set* one. Add a method to `ShaderProgram` that:

- Takes a uniform location and a glam `Mat4`.
- Calls `glUniformMatrix4fv` with a count of 1 and **transpose set to false**. glam and OpenGL both store matrices column by column, so no transpose is needed.
- Gets the 16 floats from glam's "to column array" function, or casts the matrix with bytemuck, since `Mat4` is plain data.

Two rules about uniforms:

- **The program must be active (`use_program`) before you set any of its uniforms.** OpenGL sets uniforms on the *currently bound* program, not the one you think you're talking to.
- `uniform_location` takes a C string. Rust's `c"transform"` literal works directly.

**Optional but worth it:** look up the location once, when the object or shader is created, and store it. Don't search by name every frame.

---

## 4. Object: give it a transform

Give `Object` a way to describe where it is in the world. Two options:

**Option A: store a `Mat4` directly.** This is the simplest way to follow the tutorial. You rebuild the matrix yourself each frame.

**Option B (recommended): store a small `Transform` with translation (`Vec3`), rotation (`Quat`) and scale (`Vec3`).**
- Add a method that turns it into a `Mat4` with glam's scale-rotation-translation constructor.
- This sets you up for later chapters (camera, many cubes, scene graph) without a rewrite.
- Store rotations as quaternions. You avoid gimbal lock and can blend between rotations with `slerp` later.

Then:

- Add the transform to `Object` and set it to the identity in `Object::new`, so nothing visibly changes yet.
- Give the object a way to update its transform. It currently borrows the shader and texture immutably, so change the transform through `&mut self` or by making the binding in `main` mutable.
- In `draw`, **after** `use_program` and **before** `glDrawElements`, build the matrix and upload it with the method from step 3.

**Checkpoint:** run it now. With an identity transform the brick square should look exactly as it does today. If it disappears, the cause is usually the uniform name, the matrix order in the shader, or setting the uniform before `use_program`.

---

## 5. Main loop: make it move over time

The tutorial's demo moves the container to the bottom-right and spins it continuously.

- **Get a time value.** Store a start `std::time::Instant` before the loop and read seconds elapsed each frame. This avoids depending on SDL timer functions.
- Each frame, before drawing:
  - Set the translation to something like (0.5, -0.5, 0).
  - Set the rotation to a Z-axis rotation whose angle is the elapsed time, so it spins about one radian per second.
  - Leave scale at 1, or try 0.5 as in the tutorial.
- Then call `draw`.

**Checkpoint:** the square should spin in place in the bottom-right corner.

---

## 6. Do the chapter's exercises

1. **Swap the order.** Rotate first, then translate, by building the matrix from separate pieces and multiplying them in the other order. The square should now orbit the center of the screen, not spin in place. Make sure you can explain why. That understanding is the main point of the chapter.
2. **Draw a second container.** Put it in the top-left and scale it up and down over time with `sin(time)`. With your design you don't need a second VAO: use the same `Object`, set a different transform, and call `draw` again. The uniform is uploaded per draw call, so one mesh can appear many times. This is the core idea behind instancing.
   - If the borrow checker objects to mutating the transform between draws, that's a hint to separate *mesh data* (VAO, buffers) from *instance data* (transform). Consider passing the transform into `draw`, not storing it on `Object`.

---

## 7. Known issues you'll notice (fixed in later chapters)

- **The square looks stretched when it rotates.** The window is 800×600 but clip space is a square, so it gets squashed horizontally. The next chapter ("Coordinate Systems") fixes this with a projection matrix that takes the aspect ratio into account. Don't patch it by hand now.
- **High DPI on macOS.** You set `allow_high_dpi: true`. If you ever call `glViewport`, use the drawable size, not 800×600, or you'll render into a quarter of the window.
- **Projection helpers.** When you reach the projection chapter, use glam's `_gl` projection variants (for example `perspective_rh_gl`). OpenGL's depth range is -1 to 1, and the non-`_gl` versions target 0 to 1, which is what wgpu, Metal and Vulkan use.

---

## 8. Where this leads

After this chapter, the shader's single `transform` usually becomes three uniforms: **model** (this step), **view** (the camera) and **projection** (lens and aspect ratio). If you build the `Transform` struct and the "upload a Mat4 uniform" helper now, the next two chapters are mostly a matter of adding two more uniforms and a camera struct.

### Checklist
- [ ] Vertex shader has a `mat4` uniform and uses it in `gl_Position`
- [ ] `ShaderProgram` can upload a `Mat4` (transpose = false)
- [ ] Uniform location is looked up once and stored
- [ ] `Object` (or the draw call) carries a transform, identity by default
- [ ] Uniform is set after `use_program`, before the draw
- [ ] Square spins in place in the bottom-right corner
- [ ] Exercise 1: swapped order, observed orbiting
- [ ] Exercise 2: second, scaling container drawn with the same mesh
