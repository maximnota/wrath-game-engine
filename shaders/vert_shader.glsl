#version 330 core
layout (location = 0) in vec3 pos;
layout (location = 1) in vec3 normal;
layout (location = 2) in vec2 tex;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;

out vec2 tex_coord;
out vec3 frag_normal;
out vec3 frag_pos;

void main() {
    vec4 world_pos = model * vec4(pos, 1.0);
    gl_Position = projection * view * world_pos;
    frag_pos = vec3(world_pos);
    frag_normal = mat3(transpose(inverse(model))) * normal;
    tex_coord = tex;
}
