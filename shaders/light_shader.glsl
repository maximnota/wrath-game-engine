#version 330 core
out vec4 final_color;

uniform vec4 light_color;

void main() {
    final_color = light_color;
}