// Ubisys S1-R — Power switch S1-R
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "S1-R").

import "local";

device(#{
    zigbee_model: ["S1-R (5601)"],
    model: "S1-R",
    vendor: "Ubisys",
    description: "Power switch S1-R",
    ota: true,

    from_zigbee: [local::fz_configure_device_setup()],
    to_zigbee: [local::tz_configure_device_setup()],
    endpoints: [["l1", 1], ["s1", 2], ["s2", 3]],

    extend: [
        identify(#{ endpoint_names: ["l1"] }),
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering", configure_reporting: false }),
        commands_on_off(#{ endpoint_names: ["2", "3"] }),
        commands_level_ctrl(#{ endpoint_names: ["2", "3"] }),
        commands_color_ctrl(#{ endpoint_names: ["2", "3"] }),
        // metering on endpoint 4 before series 2 (hardware version 16), else on 1
        local::poll_current_summ_delivered(()),
        local::device_setup_cluster(),
    ],

    configure: [zcl::computed(|meta| local::configure_metering(local::metering_endpoint(meta.device)))],

    // The input's genOnOff is bound to endpoint 1 when factory fresh, for local control
    // (technical reference, section 7.3.4): record that binding
    on_event: local::default_bindings([[2, "genOnOff", 1]]),
});
