import {makeHtmlInCanvasPresentation} from '@remotion/transitions';

/*
 * All transitions are WebGL shaders over both captured scenes, through
 * Remotion's HTML-in-canvas transition API (the same machinery as the
 * built-in filmBurn()). They have to be: when a scene has a transition on
 * both ends, TransitionSeries hands the captured scene from the entering
 * presentation to the exiting one, so a CSS presentation next to a canvas
 * one leaves the canvas one without an image.
 *
 * Convention for u_time: 0 shows the outgoing scene, 1 the incoming one.
 */

const VERT = `#version 300 es
in vec2 a_pos;
out vec2 v_uv;
void main() {
	v_uv = vec2(a_pos.x * 0.5 + 0.5, 0.5 - a_pos.y * 0.5);
	gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const HEADER = `#version 300 es
precision highp float;
uniform sampler2D u_prev;
uniform sampler2D u_next;
uniform float u_time;
uniform float u_param;
uniform vec2 u_res;
in vec2 v_uv;
out vec4 outColor;
#define PI 3.14159265358979
`;

// ------------------------------------------------------------ whip pan
// Both scenes travel a full frame width under a 32-tap horizontal motion blur.
const WHIP = `${HEADER}
// u_param: -1 pans toward the left, +1 toward the right
vec4 strip(float x, float y, float e) {
	float dir = -u_param;
	float s = x + dir * e;
	if (s >= 0.0 && s <= 1.0) return texture(u_prev, vec2(s, y));
	return texture(u_next, vec2(s - dir, y));
}
void main() {
	float p = clamp(u_time, 0.0, 1.0);
	float e = p < 0.5 ? 4.0 * p * p * p : 1.0 - pow(-2.0 * p + 2.0, 3.0) / 2.0;
	float blur = 0.09 * sin(PI * p);
	vec4 acc = vec4(0.0);
	for (int i = 0; i < 32; i++) {
		float o = (float(i) / 31.0 - 0.5) * blur;
		acc += strip(v_uv.x + o, v_uv.y, e);
	}
	outColor = vec4((acc / 32.0).rgb, 1.0);
}`;

// ------------------------------------------------------------ prism
// The picture splits into red, green and blue copies pushed apart
// horizontally and smeared, while the scenes cross over.
const PRISM = `${HEADER}
// u_param: the split in pixels at the middle of the transition
vec4 scene(vec2 uv, float m) {
	return mix(texture(u_prev, uv), texture(u_next, uv), m);
}
void main() {
	float p = clamp(u_time, 0.0, 1.0);
	float k = sin(PI * p);
	float m = smoothstep(0.35, 0.65, p);
	float a = u_param / u_res.x * k * u_res.x / 1920.0;
	float r = 0.0, g = 0.0, b = 0.0;
	for (int i = 0; i < 12; i++) {
		float o = (float(i) / 11.0 - 0.5) * a * 0.7;
		r += scene(v_uv + vec2(o + a, 0.0), m).r;
		g += scene(v_uv + vec2(o, 0.0), m).g;
		b += scene(v_uv + vec2(o - a, 0.0), m).b;
	}
	outColor = vec4(vec3(r, g, b) / 12.0, 1.0);
}`;

// ------------------------------------------------------------ page curl
// The outgoing page rolls around a cylinder (radius in pixels) from the right
// edge, showing its paper back, with the next scene underneath.
const CURL = `${HEADER}
bool inside(vec2 p) { return p.x >= 0.0 && p.y >= 0.0 && p.x <= u_res.x && p.y <= u_res.y; }
vec4 front(vec2 p) { return texture(u_prev, p / u_res); }
vec4 back(vec2 p) { return mix(texture(u_prev, p / u_res), vec4(0.92, 0.92, 0.9, 1.0), 0.85); }
vec4 next(vec2 p) { return texture(u_next, p / u_res); }
void main() {
	vec2 px = v_uv * u_res;
	vec2 dir = normalize(vec2(1.0, 0.22));
	float r = u_param * u_res.x / 1920.0;
	float smax = dot(u_res, dir);
	float pos = mix(smax, -r, u_time);
	float s = dot(px, dir);
	float d = s - pos;
	vec4 col;
	if (d < 0.0) {
		float s0 = pos + PI * r - d;
		vec2 src = px + (s0 - s) * dir;
		if (inside(src)) {
			col = back(src) * (0.82 + 0.18 * clamp(-d / (3.0 * r), 0.0, 1.0));
		} else {
			float edge = 2.0 * pos + PI * r - smax;
			float sh = 1.0 - 0.35 * exp(-max(edge - s, 0.0) / 30.0) * step(s, edge + 1.0);
			col = front(px) * sh;
		}
	} else if (d < r) {
		float th = asin(d / r);
		vec2 src1 = px + (pos + r * (PI - th) - s) * dir;
		vec2 src2 = px + (pos + r * th - s) * dir;
		if (inside(src1)) {
			col = back(src1) * (0.7 + 0.3 * cos(th));
		} else if (inside(src2)) {
			col = front(src2) * (0.55 + 0.45 * cos(th));
		} else {
			col = next(px) * (1.0 - 0.5 * (1.0 - d / r));
		}
	} else {
		col = next(px) * (1.0 - 0.5 * exp(-(d - r) / 50.0));
	}
	outColor = vec4(col.rgb, 1.0);
}`;

// ------------------------------------------------------------ plumbing

type ShaderProps = {param: number};

const compile = (gl: WebGL2RenderingContext, type: number, src: string) => {
	const s = gl.createShader(type)!;
	gl.shaderSource(s, src);
	gl.compileShader(s);
	if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? 'shader');
	return s;
};

const texture = (gl: WebGL2RenderingContext) => {
	const t = gl.createTexture()!;
	gl.bindTexture(gl.TEXTURE_2D, t);
	gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
	gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
	gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
	gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
	return t;
};

const shaderFor = (frag: string) => (canvas: OffscreenCanvas) => {
	const gl = canvas.getContext('webgl2', {premultipliedAlpha: true}) as WebGL2RenderingContext | null;
	if (!gl) throw new Error('Failed to create WebGL2 context');
	const program = gl.createProgram()!;
	gl.attachShader(program, compile(gl, gl.VERTEX_SHADER, VERT));
	gl.attachShader(program, compile(gl, gl.FRAGMENT_SHADER, frag));
	gl.linkProgram(program);
	if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'link');
	const prevTex = texture(gl);
	const nextTex = texture(gl);
	const vao = gl.createVertexArray();
	gl.bindVertexArray(vao);
	const buffer = gl.createBuffer();
	gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
	gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
	const aPos = gl.getAttribLocation(program, 'a_pos');
	gl.enableVertexAttribArray(aPos);
	gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);
	const u = (n: string) => gl.getUniformLocation(program, n);
	const uTime = u('u_time');
	const uParam = u('u_param');
	const uRes = u('u_res');
	const uPrev = u('u_prev');
	const uNext = u('u_next');
	return {
		clear: () => {
			gl.clearColor(0, 0, 0, 0);
			gl.clear(gl.COLOR_BUFFER_BIT);
		},
		cleanup: () => {
			gl.deleteProgram(program);
			gl.deleteTexture(prevTex);
			gl.deleteTexture(nextTex);
		},
		draw: ({
			prevImage,
			nextImage,
			width,
			height,
			time,
			passedProps,
		}: {
			prevImage: OffscreenCanvas | null;
			nextImage: OffscreenCanvas | null;
			width: number;
			height: number;
			time: number;
			passedProps: ShaderProps;
		}) => {
			if (!prevImage && !nextImage) return;
			// Measured, not documented: Remotion's time runs 0 -> 1 over the
			// transition, nextImage holds the outgoing scene and prevImage the
			// incoming one. u_prev/u_next here mean outgoing/incoming.
			const outgoing = nextImage;
			const incoming = prevImage;
			const p = !outgoing ? 1 : !incoming ? 0 : time;
			gl.viewport(0, 0, width, height);
			gl.useProgram(program);
			gl.activeTexture(gl.TEXTURE0);
			gl.bindTexture(gl.TEXTURE_2D, prevTex);
			if (outgoing) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, outgoing);
			gl.uniform1i(uPrev, 0);
			gl.activeTexture(gl.TEXTURE1);
			gl.bindTexture(gl.TEXTURE_2D, nextTex);
			if (incoming) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, incoming);
			gl.uniform1i(uNext, 1);
			gl.uniform1f(uTime, p);
			gl.uniform1f(uParam, passedProps.param);
			gl.uniform2f(uRes, width, height);
			gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
		},
	};
};

const whipPresentation = makeHtmlInCanvasPresentation<ShaderProps>(shaderFor(WHIP));
const prismPresentation = makeHtmlInCanvasPresentation<ShaderProps>(shaderFor(PRISM));
const curlPresentation = makeHtmlInCanvasPresentation<ShaderProps>(shaderFor(CURL));

export const whipPan = (toward: 'left' | 'right' = 'left') => whipPresentation({param: toward === 'left' ? -1 : 1});
export const prism = (amount = 60) => prismPresentation({param: amount});
export const pageCurl = (radius = 120) => curlPresentation({param: radius});
