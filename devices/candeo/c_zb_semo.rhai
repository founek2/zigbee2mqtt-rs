// Candeo C-ZB-SEMO — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SEMO").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SEMO", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SEMO",
    vendor: "Candeo",
    description: "Motion sensor",

    exposes: [
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("PIR sensor sensitivity (refresh and update only while active)"),
        e::enum_("keep_time", access::STATE_SET, ["10", "30", "60", "120"]).with_description("PIR keep time in seconds (refresh and update only while active)"),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
    ],

    extend: [
        battery(),
        illuminance(#{ reporting: false, scale: |v, meta| {
            let result = 10.0 ** ((v - 1) / 10000.0);
            if result > 0.0 && result <= 2200.0 {
                result = -7.969192 + 0.0151988 * result;
            } else if result > 2200.0 && result <= 2500.0 {
                result = -1069.189434 + 0.4950663 * result;
            } else if result > 2500.0 {
                result = 78029.21628 - 61.73575 * result + 0.01223567 * result ** 2;
            }
            max(result, 1.0)
        } }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
        tuya::base(),
        tuya::datapoints([
            [9, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [10, "keep_time", #{ lookup: #{ "10": tuya::enum_(0), "30": tuya::enum_(1), "60": tuya::enum_(2), "120": tuya::enum_(3) } }],
            [102, "illuminance_interval", "raw"],
        ]),
    ],
});
