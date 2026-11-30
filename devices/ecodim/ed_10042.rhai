// EcoDim ED-10042 — Zigbee LED filament light dimmable E27, globe G125, flame 2200K
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10042").

device(#{
    fingerprint: [
        #{ model_id: "TS0501B", manufacturer_name: "_TZ3210_yluvwhjc" },
    ],
    model: "ED-10042",
    vendor: "EcoDim",
    description: "Zigbee LED filament light dimmable E27, globe G125, flame 2200K",

    extend: [
        tuya::light(),
    ],
});
