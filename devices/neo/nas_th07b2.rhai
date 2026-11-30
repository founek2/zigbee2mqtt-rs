// NEO NAS-TH07B2 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/neo.ts, "NAS-TH07B2").

device(#{
    fingerprint: [
        #{ model_id: "SNZB-02", manufacturer_name: "_TZ3000_utwgoauk" },
    ],
    model: "NAS-TH07B2",
    vendor: "NEO",
    description: "Temperature & humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
