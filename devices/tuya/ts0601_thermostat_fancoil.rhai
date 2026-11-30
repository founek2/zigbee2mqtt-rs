// Tuya TS0601_thermostat_fancoil — Fan coil unit (FCU) thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_fancoil").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_xixlazkg" },
    ],
    model: "TS0601_thermostat_fancoil",
    vendor: "Tuya",
    description: "Fan coil unit (FCU) thermostat",

    exposes: [
        e::child_lock(),
        e::climate().with_setpoint("current_heating_setpoint", 10, 35, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["heat", "cool", "dry", "fan_only", "emergency_heating", "auto"], access::STATE_SET, "Mode of this device").with_fan_mode(["low", "medium", "high", "auto"], access::STATE_SET, "Mode of the fan").with_preset(["off", "on"], "Mode of this device (similar to system_mode)").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty"),
        e::numeric("error", access::STATE).with_description("Device error code reported by the thermostat").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "preset", #{ lookup: #{ "off": false, "on": true } }],
            [2, "system_mode", #{ lookup: #{ "fan_only": tuya::enum_(0), "cool": tuya::enum_(1), "dry": tuya::enum_(2), "heat": tuya::enum_(3), "auto": tuya::enum_(4), "emergency_heating": tuya::enum_(5) } }],
            [16, "current_heating_setpoint", "raw"],
            [24, "local_temperature", "divideBy10"],
            [28, "fan_mode", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "auto": tuya::enum_(3) } }],
            [35, "battery_low", "trueFalse0"],
            [40, "child_lock", "lockUnlock"],
            [44, "local_temperature_calibration", "localTemperatureCalibration"],
            [45, "error", "raw"],
        ]),
    ],
});
