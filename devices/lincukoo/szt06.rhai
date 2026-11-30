// Lincukoo SZT06 — Smart mini temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZT06").

device(#{
    fingerprint: [
        #{ model_id: "SZT06", manufacturer_name: "LINCUKOO" },
    ],
    model: "SZT06",
    vendor: "Lincukoo",
    description: "Smart mini temperature and humidity sensor",

    extend: [
        temperature(),
        humidity(),
        identify(#{ is_sleepy: true }),
        battery(#{ voltage: true }),
    ],
});
