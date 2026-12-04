// EcoDim ED-10041 — Zigbee LED filament light dimmable E27, edison ST64, flame 2200K
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10041").

device(#{
    fingerprint: [
        #{ model_id: "CCT Light", manufacturer_name: "ZigBee/CCT", manufacturer_id: 4137 },
        #{ model_id: "CCT Light", manufacturer_name: "Astuta/ZB-CCT", manufacturer_id: 4137 },
    ],
    model: "ED-10041",
    vendor: "EcoDim",
    description: "Zigbee LED filament light dimmable E27, edison ST64, flame 2200K",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
