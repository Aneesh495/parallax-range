export interface MeshBuffers {
  vao: WebGLVertexArrayObject;
  indexCount: number;
}

function uploadMesh(
  gl: WebGL2RenderingContext,
  verts: number[],
  indices: number[]
): MeshBuffers {
  const vao = gl.createVertexArray()!;
  gl.bindVertexArray(vao);

  const vbo = gl.createBuffer()!;
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(verts), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);

  const ebo = gl.createBuffer()!;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ebo);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(indices), gl.STATIC_DRAW);
  gl.bindVertexArray(null);

  return { vao, indexCount: indices.length };
}

export function createOctahedronMesh(gl: WebGL2RenderingContext): MeshBuffers {
  const faces: number[][][] = [
    [[0, 1.2, 0], [1, 0, 0], [0, 0, 1]],
    [[0, 1.2, 0], [0, 0, 1], [-1, 0, 0]],
    [[0, 1.2, 0], [-1, 0, 0], [0, 0, -1]],
    [[0, 1.2, 0], [0, 0, -1], [1, 0, 0]],
    [[0, -1.2, 0], [0, 0, 1], [1, 0, 0]],
    [[0, -1.2, 0], [-1, 0, 0], [0, 0, 1]],
    [[0, -1.2, 0], [0, 0, -1], [-1, 0, 0]],
    [[0, -1.2, 0], [1, 0, 0], [0, 0, -1]],
  ];
  const verts: number[] = [];
  const indices: number[] = [];
  faces.forEach(([a, b, c], i) => {
    const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2];
    const vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;
    const nl = Math.hypot(nx, ny, nz) || 1;
    nx /= nl; ny /= nl; nz /= nl;
    const base = i * 3;
    verts.push(a[0], a[1], a[2], nx, ny, nz);
    verts.push(b[0], b[1], b[2], nx, ny, nz);
    verts.push(c[0], c[1], c[2], nx, ny, nz);
    indices.push(base, base + 1, base + 2);
  });
  return uploadMesh(gl, verts, indices);
}

export function createSphereMesh(gl: WebGL2RenderingContext, rings = 8, sectors = 14): MeshBuffers {
  const verts: number[] = [];
  const indices: number[] = [];
  for (let i = 0; i <= rings; i++) {
    const phi = (i / rings) * Math.PI;
    for (let j = 0; j <= sectors; j++) {
      const theta = (j / sectors) * Math.PI * 2;
      const x = Math.cos(theta) * Math.sin(phi);
      const y = Math.cos(phi);
      const z = Math.sin(theta) * Math.sin(phi);
      verts.push(x, y, z, x, y, z);
    }
  }
  const stride = sectors + 1;
  for (let i = 0; i < rings; i++) {
    for (let j = 0; j < sectors; j++) {
      const a = i * stride + j;
      const b = (i + 1) * stride + j;
      const c = (i + 1) * stride + (j + 1);
      const d = i * stride + (j + 1);
      indices.push(a, b, d, b, c, d);
    }
  }
  return uploadMesh(gl, verts, indices);
}
