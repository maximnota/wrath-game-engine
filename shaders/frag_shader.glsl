#version 330 core
#define MAX_LIGHTS 16
in vec2 tex_coord;
in vec3 frag_normal;
in vec3 frag_pos;

out vec4 final_color;

uniform sampler2D the_texture;

uniform vec4 color;
uniform vec4 ambient_color;
uniform vec3 view_pos;
uniform vec3 fog_color;
uniform float fog_density;

uniform int light_count;
uniform vec3 light_positions[MAX_LIGHTS];
uniform vec3 light_colors[MAX_LIGHTS];
uniform float light_ranges[MAX_LIGHTS];

const float SPECULAR_STRENGTH = 0.5;
const float SHININESS = 32.0;

float attenuation(float distance, float range) {
    if (range > 1.0e8) {
        return 1.0;
    }
    float ratio = distance / range;
    float window = clamp(1.0 - ratio * ratio * ratio * ratio, 0.0, 1.0);
    return window * window / (1.0 + 4.0 * ratio * ratio);
}

void main() {
    vec4 texture_color = texture(the_texture, tex_coord);

    vec3 normal = normalize(frag_normal);
    if (!gl_FrontFacing) {
        normal = -normal;
    }
    vec3 view_dir = normalize(view_pos - frag_pos);

    vec3 lighting = vec3(0.0);
    for (int i = 0; i < light_count; i++) {
        vec3 to_light = light_positions[i] - frag_pos;
        float distance = length(to_light);
        vec3 light_dir = to_light / max(distance, 0.0001);
        float diff = max(dot(normal, light_dir), 0.0);
        vec3 reflect_dir = reflect(-light_dir, normal);
        float spec = pow(max(dot(view_dir, reflect_dir), 0.0), SHININESS);
        lighting += (diff + SPECULAR_STRENGTH * spec) * light_colors[i] * attenuation(distance, light_ranges[i]);
    }

    vec3 rgb = (ambient_color.rgb + lighting) * color.rgb * texture_color.rgb;
    float fog_amount = fog_density * length(view_pos - frag_pos);
    rgb = mix(fog_color, rgb, exp(-fog_amount * fog_amount));
    final_color = vec4(rgb, color.a * texture_color.a);
    if (final_color.a < 0.5) {
        discard;
    }
}
