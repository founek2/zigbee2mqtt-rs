// HOBEIAN ZG-301Z-MOTO — Curtain Motor Controller
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-301Z-MOTO").

device(#{
    zigbee_model: ["ZG-301Z-MOTO"],
    model: "ZG-301Z-MOTO",
    vendor: "HOBEIAN",
    description: "Curtain Motor Controller",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("cur_calibration", access::STATE_SET, ["start", "end"]).with_description("Curtain calibration"),
        e::enum_("control_back", access::STATE_SET, ["forward", "back"]).with_description("Set curtain control back"),
        e::numeric("tr_timecon", access::STATE_SET).with_unit("s").with_description("Quick Calibrate").with_value_min(0).with_value_max(120).with_value_step(1),
        e::enum_("switch_type", access::STATE_SET, ["flip_switch", "sync_switch", "button_switch"]).with_description("Set curtain controller switch type"),
        e::enum_("indicator_mode", access::STATE_SET, ["relay", "pos", "none"]).with_description("Set Controller indicator mode"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "cur_calibration", #{ lookup: #{ "start": tuya::enum_(0), "end": tuya::enum_(1) } }],
            [8, "control_back", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [10, "tr_timecon", "raw"],
            [14, "indicator_mode", #{ lookup: #{ "relay": tuya::enum_(0), "pos": tuya::enum_(1), "none": tuya::enum_(2) } }],
            [101, "switch_type", #{ lookup: #{ "flip_switch": tuya::enum_(0), "sync_switch": tuya::enum_(1), "button_switch": tuya::enum_(2) } }],
        ]),
    ],
});
