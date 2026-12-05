import * as THREE from 'three';

/**
 * Phong with a view-dependent rim term, the closest stock analogue of nippo's
 * Material { gloss, shininess, rim }.
 */
export const rimPhong = (opts: THREE.MeshPhongMaterialParameters & {rim: number}) => {
	const {rim, ...rest} = opts;
	const m = new THREE.MeshPhongMaterial(rest);
	m.onBeforeCompile = (shader) => {
		shader.uniforms.uRim = {value: rim};
		shader.fragmentShader = shader.fragmentShader
			.replace('#include <common>', '#include <common>\nuniform float uRim;')
			.replace(
				'#include <opaque_fragment>',
				'outgoingLight += vec3(uRim) * pow(1.0 - abs(dot(normalize(normal), normalize(vViewPosition))), 3.0);\n#include <opaque_fragment>',
			);
	};
	return m;
};
