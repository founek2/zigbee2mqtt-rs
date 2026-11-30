// HZC Electric S902M-ZG — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "S902M-ZG").

device(#{
    fingerprint: [
        #{ model_id: "MotionSensor-ZB3.0", manufacturer_name: "Shyugj" },
    ],
    model: "S902M-ZG",
    vendor: "HZC Electric",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    extend: [
        illuminance(),
    ],
});
