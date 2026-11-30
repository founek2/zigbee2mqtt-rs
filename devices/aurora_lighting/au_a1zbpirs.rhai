// Aurora Lighting AU-A1ZBPIRS — AOne PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBPIRS").

device(#{
    zigbee_model: ["MotionSensor51AU"],
    model: "AU-A1ZBPIRS",
    vendor: "Aurora Lighting",
    description: "AOne PIR sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],

    extend: [
        illuminance(),
    ],
});
