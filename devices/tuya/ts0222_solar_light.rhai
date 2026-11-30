// Tuya TS0222_solar_light — Solar light sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0222_solar_light").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_j6adk9id" },
    ],
    model: "TS0222_solar_light",
    vendor: "Tuya",
    description: "Solar light sensor",

    extend: [
        illuminance(),
        battery(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
