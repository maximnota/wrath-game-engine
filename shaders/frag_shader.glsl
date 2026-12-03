#version 330 core
in vec2 tex_coord;

out vec4 final_color;

uniform sampler2D the_texture;

void main() {
    final_color = texture(the_texture, tex_coord);
    if (final_color.a < 0.5) {
        discard;
    }
}