// Tuya TS0222_temperature_humidity — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0222_temperature_humidity").

device(#{
    fingerprint: [
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_kky16aay" },
        #{ model_id: "TS0222", manufacturer_name: "_TZE204_myd45weu" },
        #{ model_id: "TS0222", manufacturer_name: "_TZ3000_ceplrhnu" },
    ],
    model: "TS0222_temperature_humidity",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",
    white_label: [
        #{ vendor: "Tuya", model: "QT-07S", description: "Soil sensor", fingerprint: [#{ manufacturer_name: "_TZE204_myd45weu" }] },
    ],

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [#{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = fz::humidity().convert(msg, meta);
               if result != () && result.humidity != () { result.humidity *= 10; }
               result
           } }, fz::battery(), fz::temperature()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
