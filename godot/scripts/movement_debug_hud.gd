extends CanvasLayer

@onready var player: CharacterBody3D = $"../Player"
@onready var readout: Label = $Panel/Readout

func _process(_delta: float) -> void:
    if not is_instance_valid(player):
        return
    var horizontal_speed := Vector2(player.velocity.x, player.velocity.z).length()
    var grounded := player.is_on_floor()
    var surfing_now := bool(player.get("surfing"))
    readout.text = "QUACHER MOVEMENT TEST\n" \
        + "SPEED   %6.1f u/s\n" % horizontal_speed \
        + "VERTICAL %6.1f u/s\n" % player.velocity.y \
        + "STATE   %s" % ("GROUND" if grounded else ("SURF" if surfing_now else "AIR"))
