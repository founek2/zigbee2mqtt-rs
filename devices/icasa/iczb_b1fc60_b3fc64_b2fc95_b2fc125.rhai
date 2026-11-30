// iCasa ICZB-B1FC60/B3FC64/B2FC95/B2FC125 — Zigbee 3.0 Filament Lamp 60/64/95/125 mm, 806 lumen, dimmable, clear
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-B1FC60/B3FC64/B2FC95/B2FC125").

device(#{
    zigbee_model: ["ICZB-FC"],
    model: "ICZB-B1FC60/B3FC64/B2FC95/B2FC125",
    vendor: "iCasa",
    description: "Zigbee 3.0 Filament Lamp 60/64/95/125 mm, 806 lumen, dimmable, clear",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
