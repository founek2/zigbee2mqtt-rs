// Ajax Online ZB-CCT_Filament — Zigbee LED filament light dimmable E27, edison ST64, flame 2200K
// Port of the zigbee-herdsman-converters definition (src/devices/ajax_online.ts, "ZB-CCT_Filament").

device(#{
    fingerprint: [
        #{ model_id: "CCT Light", manufacturer_name: "ZB/Ajax Online", manufacturer_id: 4137 },
    ],
    model: "ZB-CCT_Filament",
    vendor: "Ajax Online",
    description: "Zigbee LED filament light dimmable E27, edison ST64, flame 2200K",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] } }),
    ],
});
