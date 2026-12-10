// Tuya TS0601_vibration_alarm_sensor — Vibration alarm sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "TS0601_vibration_alarm_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_aghfucwi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_2qx7sivb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_8sejxcue" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_7trh4ihp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_aghfucwi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_2qx7sivb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_8sejxcue" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_7trh4ihp" },
    ],
    model: "TS0601_vibration_alarm_sensor",
    vendor: "Tuya",
    description: "Vibration alarm sensor",
    white_label: [
        #{ vendor: "Lincukoo", model: "V04-Z10T", description: "Vibration alarm sensor", fingerprint: [#{ manufacturer_name: "_TZE284_aghfucwi" }, #{ manufacturer_name: "_TZE2841000000_aghfucwi" }] },
        #{ vendor: "Lincukoo", model: "V06-Z10T", description: "Mini vibration sensor", fingerprint: [#{ manufacturer_name: "_TZE284_2qx7sivb" }, #{ manufacturer_name: "_TZE2841000000_2qx7sivb" }] },
        #{ vendor: "Lincukoo", model: "V04-Z20T" },
        #{ vendor: "Nous", model: "E14" },
    ],

    exposes: |device, options| {
        let exposes = [
            e::enum_("alarm_status", access::STATE, ["normal", "alarm"]).with_description("Indicates when vibration is detected"),
            e::enum_("sensitivity", access::STATE_SET, ["low", "middle", "high"]).with_description("Sensitivity level of the sensor").with_category("config"),
        ];
        if device.manufacturer_name in ["_TZE2841000000_aghfucwi", "_TZE284_aghfucwi"] {
            exposes += [
                e::enum_("dismiss_alarm", access::STATE_SET, ["DISMISS"]).with_description("Stop the buzzer for the current alarm"),
                e::binary("silent_mode", access::STATE_SET, "ON", "OFF").with_description("Mute the buzzer for all alarms").with_category("config"),
                e::battery(),
            ];
        } else if device.manufacturer_name in ["_TZE2841000000_2qx7sivb", "_TZE284_2qx7sivb"] {
            exposes += [
                e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
            ];
        } else {
            exposes += [
                e::enum_("dismiss_alarm", access::STATE_SET, ["DISMISS"]).with_description("Stop the buzzer for the current alarm"),
                e::binary("silent_mode", access::STATE_SET, "ON", "OFF").with_description("Mute the buzzer for all alarms").with_category("config"),
                e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
            ];
        }
        exposes
    },

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [1, "alarm_status", "alarmStatus"],
            [3, "battery_state", "batteryState"],
            [4, "battery", "raw"],
            [101, "sensitivity", "sensitivity"],
            [102, "dismiss_alarm", "dismiss"],
            [103, "silent_mode", "onOff"],
        ]),
    ],
});
