// Livolo TI0001-cover — Zigbee roller blind motor
// Port of the zigbee-herdsman-converters definition (src/devices/livolo.ts, "TI0001-cover").

import "local";

device(#{
    zigbee_model: ["TI0001-cover"],
    model: "TI0001-cover",
    vendor: "Livolo",
    description: "Zigbee roller blind motor",
    from_zigbee: [local::fz_cover_state(), fz::command_off(),
                  local::prevent_disconnect(2, |data| local::echo_payload(2050, data))],
    to_zigbee: [local::tz_cover_state(), local::tz_cover_position(), local::tz_cover_options()],
    exposes: [
        e::cover_position().set_access("position", access::STATE_SET),
        e::composite("options", "options", access::STATE_SET).with_description("Motor options")
            .with_feature(e::numeric("motor_speed", access::STATE_SET).with_value_min(20).with_value_max(40).with_description("Motor speed").with_unit("rpm"))
            .with_feature(e::enum_("motor_direction", access::STATE_SET, ["FORWARD", "REVERSE"]).with_description("Motor direction")),
        e::binary("moving", access::STATE, true, false).with_description("Motor is moving"),
    ],
    extend: [local::poll()],
});
