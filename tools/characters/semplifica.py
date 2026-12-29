"""Blender: riduce i triangoli dei pezzi e stende le UV. Il Python di Blender non ha numpy: si scambiano array grezzi.
blender -b --python semplifica.py -- cartella"""
import bpy, json, math, sys
from array import array
D = sys.argv[sys.argv.index('--') + 1]; info = json.load(open(f'{D}/info.json')); objs = []
def load(name, kind):
    a = array(kind); b = open(f'{D}/{name}', 'rb').read(); a.frombytes(b); return a
bpy.ops.wm.read_factory_settings(use_empty=True)
for i, (target, _) in enumerate(info['pezzi']):
    v, t, w = load(f'v{i}', 'f'), load(f't{i}', 'i'), load(f'w{i}', 'b'); me = bpy.data.meshes.new(f'p{i}'); nt = len(t) // 3
    me.vertices.add(len(v) // 3); me.vertices.foreach_set('co', v); me.loops.add(len(t)); me.loops.foreach_set('vertex_index', t)
    me.polygons.add(nt); me.polygons.foreach_set('loop_start', array('i', range(0, len(t), 3))); me.update(calc_edges=True)
    o = bpy.data.objects.new(f'p{i}', me); bpy.context.collection.objects.link(o); bpy.context.view_layer.objects.active = o
    g = o.vertex_groups.new(name='densita'); levels = {}
    for k, q in enumerate(w): levels.setdefault(q, []).append(k)
    for q, sel in levels.items(): g.add(sel, q / 7, 'REPLACE')
    m = o.modifiers.new('d', 'DECIMATE'); m.ratio = min(1, target / nt); m.vertex_group = 'densita'; m.invert_vertex_group = True; m.vertex_group_factor = 1.0; m.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier='d')
    at = me.attributes.new('pezzo', 'INT', 'FACE'); at.data.foreach_set('value', array('i', [i] * len(me.polygons))); objs.append(o)
for o in objs: o.select_set(True)
bpy.context.view_layer.objects.active = objs[0]; bpy.ops.object.join(); me = objs[0].data
def get(coll, attr, n, kind): a = array(kind, bytes(4 * n)); coll.foreach_get(attr, a); return a
co = get(me.vertices, 'co', len(me.vertices) * 3, 'f'); piece = get(me.attributes['pezzo'].data, 'value', len(me.polygons), 'i'); tri = get(me.loops, 'vertex_index', len(me.loops), 'i')
# viso e mani ricevono piu' pixel: li ingrandisco solo mentre stendo le UV
of = [0] * len(me.vertices); fx, fy, fz, fk = info['viso']; big = array('f', co)
for k, v in enumerate(tri): of[v] = piece[k // 3]
for v, p in enumerate(of):
    x, y, z = co[3*v:3*v+3]; k = info['pezzi'][p][1]
    # il viso si gonfia attorno al suo centro: dall'origine le facce si piegherebbero su se stesse
    e = (fk - 1) * math.exp(-((x-fx)**2 + (y-fy)**2 + (z-fz)**2) / .085**2) if p == 1 else 0
    big[3*v:3*v+3] = array('f', ((x + (x-fx)*e)*k, (y + (y-fy)*e)*k, (z + (z-fz)*e)*k))
me.vertices.foreach_set('co', big); me.update()
bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=.002, area_weight=.6, correct_aspect=False, scale_to_bounds=False)
bpy.ops.uv.select_all(action='SELECT'); bpy.ops.uv.pack_islands(rotate=True, margin_method='FRACTION', margin=.0022, shape_method='CONCAVE', scale=True)
bpy.ops.object.mode_set(mode='OBJECT'); uv = get(me.uv_layers.active.data, 'uv', len(me.loops) * 2, 'f')
for n, a in (('v', co), ('t', tri), ('uv', uv), ('pezzo', piece)): open(f'{D}/o_{n}', 'wb').write(a.tobytes())
