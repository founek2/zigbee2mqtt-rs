// easyiot ZB-LTH01 — Zigbee light and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-LTH01").

device(#{
    fingerprint: [
        #{ model_id: "ZB-LTH01", manufacturer_name: "easyiot" },
    ],
    model: "ZB-LTH01",
    vendor: "easyiot",
    description: "Zigbee light and temperature sensor",

    extend: [
        temperature(),
        humidity(),
        illuminance(),
        battery(),
    ],
});
