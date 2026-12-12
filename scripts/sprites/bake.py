import bpy, numpy as np, os
for index,(hero,gear,attack) in enumerate([('Rogue_Hooded',['2H_Crossbow'],'2H_Ranged_Shooting'),('Knight',['1H_Sword','Badge_Shield'],'1H_Melee_Attack_Slice_Diagonal'),('Mage',['2H_Staff'],'Spellcast_Shoot')]):
 bpy.ops.wm.read_factory_settings(use_empty=True)
 bpy.ops.import_scene.gltf(filepath=os.path.abspath(hero+'.glb'))
 scene=bpy.context.scene
 rig=bpy.data.objects['Rig']
 rig.animation_data.use_nla=False
 img=bpy.data.images[0]
 w,h=img.size; pix=np.empty(w*h*4,dtype='f');img.pixels.foreach_get(pix)
 pix=pix.reshape(h,w,4)
 objects=[o for o in scene.objects if o.type=='MESH' and (o.name.startswith(hero.split('_')[0]+'_') or o.name in gear)]
 frames=[]
 for key,n in [('Idle',4),('Running_A',10),(attack,10)]:
  act=bpy.data.actions[key];rig.animation_data.action=act;rig.animation_data.action_slot=act.slots[0]
  for j in range(n):
   frame=act.frame_range[1]*j/n
   scene.frame_set(int(frame),subframe=frame%1)
   dg=bpy.context.evaluated_depsgraph_get()
   parts=[]
   for o in objects:
    obj=o.evaluated_get(dg);m=obj.to_mesh();m.calc_loop_triangles()
    v=np.empty(len(m.vertices)*3,dtype='f');m.vertices.foreach_get('co',v)
    mat=np.array(obj.matrix_world)
    v=v.reshape(-1,3)@mat[:3,:3].T+mat[:3,3]
    t=np.empty(len(m.loop_triangles)*3,dtype='i');m.loop_triangles.foreach_get('vertices',t)
    loops=np.empty_like(t);m.loop_triangles.foreach_get('loops',loops)
    uv=np.empty(len(m.loops)*2,dtype='f');m.uv_layers.active.data.foreach_get('uv',uv)
    uv=uv.reshape(-1,2)[loops].reshape(-1,3,2).mean(1)
    rgb=pix[(uv[:,1]*h).astype(int)%h,(uv[:,0]*w).astype(int)%w,:3]
    parts.append(np.hstack([v[t].reshape(-1,9),rgb]))
    obj.to_mesh_clear()
   frames.append(np.vstack(parts))
 out=np.stack(frames).astype('f')
 np.save(str(index),out)
 print(hero,out.shape,out[0,:,:9].reshape(-1,3).min(0),out[0,:,:9].reshape(-1,3).max(0))
