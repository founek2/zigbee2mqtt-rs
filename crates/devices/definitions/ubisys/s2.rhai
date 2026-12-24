// Ubisys S2 — Power switch S2
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "S2").

import "local";

device(#{
    zigbee_model: ["S2 (5502)", "S2-R (5602)"],
    model: "S2",
    vendor: "Ubisys",
    description: "Power switch S2",
    ota: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::action(["toggle_s1", "toggle_s2", "on_s1", "on_s2", "off_s1", "off_s2", "recall_*_s1", "recal_*_s2",
                   "brightness_move_up_s1", "brightness_move_up_s2", "brightness_move_down_s1",
                   "brightness_move_down_s2", "brightness_stop_s1", "brightness_stop_s2"]),
        e::power_on_behavior().with_endpoint("l1"),
        e::power_on_behavior().with_endpoint("l2"),
        e::power().with_access(access::STATE_GET),
        e::energy().with_access(access::STATE_GET),
    ],

    from_zigbee: [fz::on_off(), fz::metering(), fz::command_toggle(), fz::command_on(), fz::command_off(),
                  fz::command_recall(), fz::command_move(), fz::command_stop(), fz::power_on_behavior(),
                  local::fz_configure_device_setup()],
    to_zigbee: [tz::on_off(), tz::metering_power(), local::tz_configure_device_setup(), tz::power_on_behavior(),
                tz::currentsummdelivered()],
    endpoints: [["l1", 1], ["l2", 2], ["s1", 3], ["s2", 4]],
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    extend: [
        local::device_setup_cluster(),
        local::poll_current_summ_delivered(5),
        identify(#{ endpoint_names: ["l1", "l2"] }),
    ],

    configure: local::configure_metering(5),

    // When factory fresh the inputs' genOnOff are bound to endpoints 1 and 2, for local control
    // (technical reference, sections 7.4.4 and 7.5.4): record those bindings
    on_event: local::default_bindings([[3, "genOnOff", 1], [4, "genOnOff", 2]]),
});
