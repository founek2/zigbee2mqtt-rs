// OSRAM ST8AU-CON — OSRAM SubstiTUBE T8 Advanced UO Connected
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "ST8AU-CON").

device(#{
    zigbee_model: ["SubstiTube", "Connected Tube Z3"],
    model: "ST8AU-CON",
    vendor: "OSRAM",
    description: "OSRAM SubstiTUBE T8 Advanced UO Connected",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
