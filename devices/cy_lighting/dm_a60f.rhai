// CY-LIGHTING DM A60F — 6W smart dimmable E27 lamp 2700K
// Port of the zigbee-herdsman-converters definition (src/devices/cy_lighting.ts, "DM A60F").

device(#{
    zigbee_model: ["DM A60F"],
    model: "DM A60F",
    vendor: "CY-LIGHTING",
    description: "6W smart dimmable E27 lamp 2700K",

    extend: [
        light(),
    ],
});
