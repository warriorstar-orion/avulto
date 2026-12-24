from avulto import DMI, Dir, IconState


def test_dmi_info(dmi: DMI):
    assert dmi.icon_height == 32
    assert dmi.icon_width == 32

    red_circle = dmi.state("red_circle")
    assert not red_circle.movement
    assert red_circle.frames == 1


def test_dmi_creation():
    red = bytes((255, 0, 0, 255)) * (32 * 32)
    green = bytes((0, 255, 0, 255)) * (32 * 32)
    yellow = bytes((255, 255, 0, 255)) * (32 * 32)
    blue = bytes((0, 0, 255, 255)) * (32 * 32)
    state = IconState.from_data(
        {
            Dir.SOUTH: [red],
            Dir.NORTH: [green],
            Dir.EAST: [blue],
            Dir.WEST: [yellow],
        },
        name="foo",
    )
    dmi = DMI.new((32, 32))
    dmi.states.append(state)
    dmi.save_to("output.dmi")
