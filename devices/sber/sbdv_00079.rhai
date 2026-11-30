// Sber SBDV-00079 — Smart temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00079").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_zfirri2d" },
    ],
    model: "SBDV-00079",
    vendor: "Sber",
    description: "Smart temperature and humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
