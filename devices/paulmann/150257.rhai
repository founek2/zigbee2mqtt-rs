// Paulmann 150257 — SimpLED SmartHome dimmable RGB LED-stripe
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "150257").

device(#{
    fingerprint: [
        #{ model_id: "RGB", manufacturer_name: "Paulmann Licht GmbH" },
    ],
    model: "150257",
    vendor: "Paulmann",
    description: "SimpLED SmartHome dimmable RGB LED-stripe",

    extend: [
        light(#{ color: true }),
    ],
});
