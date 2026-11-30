// Light Solutions 91-943-PRO — LED Controller 12/24v
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "91-943-PRO").

device(#{
    zigbee_model: ["91-943-PRO-SINGLE"],
    model: "91-943-PRO",
    vendor: "Light Solutions",
    description: "LED Controller 12/24v",

    extend: [
        light(),
    ],
});
