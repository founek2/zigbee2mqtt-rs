// Tuya AE-5503-S-H-ZIGBEE — Sauna thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AE-5503-S-H-ZIGBEE").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_eaasry7v" },
    ],
    model: "AE-5503-S-H-ZIGBEE",
    vendor: "Tuya",
    description: "Sauna thermostat",

    exposes: [
        e::child_lock(),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_setpoint("current_heating_setpoint", 0, 120, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [16, "current_heating_setpoint", "raw"],
            [24, "local_temperature", "raw"],
            [40, "child_lock", "lockUnlock"],
        ]),
    ],
});
