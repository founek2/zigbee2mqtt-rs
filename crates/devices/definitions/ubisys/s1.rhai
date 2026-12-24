// Ubisys S1 — Power switch S1
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "S1").

import "local";

device(#{
    zigbee_model: ["S1 (5501)"],
    model: "S1",
    vendor: "Ubisys",
    description: "Power switch S1",
    ota: true,

    from_zigbee: [local::fz_configure_device_setup()],
    to_zigbee: [local::tz_configure_device_setup()],
    endpoints: [["l1", 1], ["s1", 2]],

    extend: [
        identify(#{ endpoint_names: ["l1"] }),
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering", configure_reporting: false }),
        commands_on_off(#{ endpoint_names: ["2"] }),
        commands_level_ctrl(#{ endpoint_names: ["2"] }),
        commands_color_ctrl(#{ endpoint_names: ["2"] }),
        local::poll_current_summ_delivered(3),
        local::device_setup_cluster(),
    ],

    configure: local::configure_metering(3),

    // The input's genOnOff is bound to endpoint 1 when factory fresh, for local control
    // (technical reference, section 7.3.4): record that binding
    on_event: local::default_bindings([[2, "genOnOff", 1]]),
});
