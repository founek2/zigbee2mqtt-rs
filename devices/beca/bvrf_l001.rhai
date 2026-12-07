// Beca BVRF-L001 — VRF/VRV central air-conditioning thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/beca.ts, "BVRF-L001").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_6ewjlefg" },
    ],
    model: "BVRF-L001",
    vendor: "Beca",
    description: "VRF/VRV central air-conditioning thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat on or off independently of the operating mode"),
        e::climate().with_system_mode(["cool", "heat", "fan_only", "dry"], access::STATE_SET, "Mode of this device").with_fan_mode(["auto", "low", "medium", "high"], access::STATE_SET, "Mode of the fan").with_setpoint("current_heating_setpoint", 16, 32, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device"),
        e::child_lock(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "system_mode", #{ lookup: #{ "cool": tuya::enum_(0), "heat": tuya::enum_(1), "fan_only": tuya::enum_(2), "dry": tuya::enum_(3) } }],
            [16, "current_heating_setpoint", #{ from: #{ divide_by: 10 }, to: |v, meta| {
                let n = js_number(v);
                if type_of(v) == "string" || n != n.floor() || n < 16.0 || n > 32.0 {
                    throw `current_heating_setpoint must be an integer from 16 to 32 °C: ${v}`;
                }
                n * 10.0
            } }],
            [24, "local_temperature", "divideBy10FromOnly"],
            [40, "child_lock", "lockUnlock"],
            [49, "fan_mode", #{ lookup: #{ "auto": tuya::enum_(0), "low": tuya::enum_(1), "medium": tuya::enum_(2), "high": tuya::enum_(3) } }],
        ]),
    ],
});
