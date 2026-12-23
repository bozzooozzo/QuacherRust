extends CharacterBody3D
class_name QuacherFpsController

@export_group("View")
@export var mouse_sensitivity: float = 0.0022
@export_range(70.0, 120.0, 1.0) var field_of_view: float = 100.0

@export_group("Movement")
@export var max_speed: float = 320.0
@export var ground_acceleration: float = 10.0
@export var air_acceleration: float = 10.0
@export var air_speed_cap: float = 45.0
@export var ground_friction: float = 4.0
@export var stop_speed: float = 100.0
@export var jump_speed: float = 270.0
@export var gravity_strength: float = 800.0
@export var surf_air_cap: float = 115.0
@export var auto_hop: bool = false

@onready var camera: Camera3D = $Camera3D
var yaw: float = 0.0
var pitch: float = 0.0
var jump_was_held: bool = false
var surfing: bool = false

func _ready() -> void:
    floor_snap_length = 0.2
    floor_max_angle = deg_to_rad(50.0)
    safe_margin = 0.03
    camera.current = true
    camera.fov = field_of_view
    Input.mouse_mode = Input.MOUSE_MODE_CAPTURED

func _unhandled_input(event: InputEvent) -> void:
    if event is InputEventKey and event.pressed and event.keycode == KEY_ESCAPE:
        Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
    elif event is InputEventMouseButton and event.pressed:
        Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
    elif event is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
        yaw -= event.relative.x * mouse_sensitivity
        pitch = clampf(pitch - event.relative.y * mouse_sensitivity, deg_to_rad(-89.0), deg_to_rad(89.0))
        rotation.y = yaw
        camera.rotation.x = pitch

func _physics_process(delta: float) -> void:
    var forward_input := float(Input.is_key_pressed(KEY_W)) - float(Input.is_key_pressed(KEY_S))
    var side_input := float(Input.is_key_pressed(KEY_D)) - float(Input.is_key_pressed(KEY_A))
    var wish_local := Vector3(side_input, 0.0, -forward_input)
    if wish_local.length_squared() > 1.0:
        wish_local = wish_local.normalized()
    var wish_dir := (global_transform.basis * wish_local).normalized()
    var jump_held := Input.is_key_pressed(KEY_SPACE)
    var wants_jump := jump_held and (auto_hop or not jump_was_held)

    var jumped := is_on_floor() and wants_jump
    if jumped:
        velocity.y = jump_speed
    elif not is_on_floor():
        velocity.y -= gravity_strength * delta

    if is_on_floor():
        if not jumped:
            _apply_friction(delta)
        _accelerate(wish_dir, max_speed, max_speed, ground_acceleration, delta)
    else:
        var cap := surf_air_cap if surfing else air_speed_cap
        _accelerate(wish_dir, max_speed, cap, air_acceleration, delta)

    jump_was_held = jump_held
    surfing = false
    move_and_slide()

    if not is_on_floor():
        for index in range(get_slide_collision_count()):
            var collision := get_slide_collision(index)
            var normal := collision.get_normal()
            if normal.y > -0.15 and normal.y < 0.65 and velocity.dot(normal) < 0.0:
                velocity = velocity.slide(normal)
                surfing = true

func _apply_friction(delta: float) -> void:
    var horizontal := Vector3(velocity.x, 0.0, velocity.z)
    var speed := horizontal.length()
    if speed < 0.001:
        velocity.x = 0.0
        velocity.z = 0.0
        return
    var control := maxf(speed, stop_speed)
    var drop := control * ground_friction * delta
    var new_speed := maxf(0.0, speed - drop)
    horizontal *= new_speed / speed
    velocity.x = horizontal.x
    velocity.z = horizontal.z

func _accelerate(wish_dir: Vector3, wish_speed: float, speed_cap: float, acceleration: float, delta: float) -> void:
    if wish_dir.length_squared() < 0.0001:
        return
    var target_speed := minf(wish_speed, speed_cap)
    var current_speed := velocity.dot(wish_dir)
    var add_speed := target_speed - current_speed
    if add_speed <= 0.0:
        return
    var accel_speed := minf(acceleration * delta * wish_speed, add_speed)
    velocity += wish_dir * accel_speed
