// HZC Electric S093TH-ZG — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hzc_electric.ts, "S093TH-ZG").

device(#{
    zigbee_model: ["TempAndHumSensor-ZB3.0"],
    model: "S093TH-ZG",
    vendor: "HZC Electric",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::linkquality_from_basic()],
});
