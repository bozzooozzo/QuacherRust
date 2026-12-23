extends Node3D
## Lightweight collision-backed movement test course. All dimensions use Quacher units.

func _ready() -> void:
    _make_box("StartPlatform", Vector3(0, 7, -95), Vector3(180, 14, 110), Color("#26384a"))
    _make_box("MainRamp", Vector3(0, 45, -275), Vector3(180, 12, 250), Color("#287a91"), Vector3(20, 0, 0))
    _make_box("LandingPlatform", Vector3(0, 78, -440), Vector3(230, 14, 150), Color("#344c62"))
    _make_box("BunnyhopBlock_A", Vector3(0, 18, 105), Vector3(80, 36, 80), Color("#4b5969"))
    _make_box("BunnyhopBlock_B", Vector3(0, 34, 235), Vector3(80, 68, 80), Color("#4b5969"))
    _make_box("BunnyhopBlock_C", Vector3(0, 50, 365), Vector3(80, 100, 80), Color("#4b5969"))

    # Slanted side walls form a broad surf practice lane beside the main ramp.
    _make_box("SurfWall_Left", Vector3(-155, 48, -270), Vector3(18, 110, 300), Color("#a65d37"), Vector3(0, 0, -12))
    _make_box("SurfWall_Right", Vector3(155, 48, -270), Vector3(18, 110, 300), Color("#a65d37"), Vector3(0, 0, 12))

    # Visual lane markers and start/finish strips.
    _make_box("StartStripe", Vector3(0, 0.4, -28), Vector3(180, 0.8, 5), Color("#e6b84a"), Vector3.ZERO, false)
    _make_box("RampStripe", Vector3(0, 17, -275), Vector3(4, 1, 245), Color("#e6b84a"), Vector3(20, 0, 0), false)
    _make_box("FinishStripe", Vector3(0, 56, -440), Vector3(230, 1, 5), Color("#65d6a5"), Vector3.ZERO, false)


func _make_box(
    box_name: String,
    box_position: Vector3,
    box_size: Vector3,
    color: Color,
    box_rotation_degrees: Vector3 = Vector3.ZERO,
    solid: bool = true
) -> void:
    var body := StaticBody3D.new()
    body.name = box_name
    body.position = box_position
    body.rotation_degrees = box_rotation_degrees
    add_child(body)

    var mesh_instance := MeshInstance3D.new()
    var box_mesh := BoxMesh.new()
    box_mesh.size = box_size
    mesh_instance.mesh = box_mesh
    var material := StandardMaterial3D.new()
    material.albedo_color = color
    material.roughness = 0.78
    material.metallic = 0.08
    mesh_instance.material_override = material
    body.add_child(mesh_instance)

    if solid:
        var collision := CollisionShape3D.new()
        var shape := BoxShape3D.new()
        shape.size = box_size
        collision.shape = shape
        body.add_child(collision)
