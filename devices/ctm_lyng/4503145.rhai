// CTM Lyng 4503145 — NorLum Dim OP, 2-250W rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "4503145").

device(#{
    fingerprint: [
        #{ model_id: "DIMMER", manufacturer_name: "NorLum Dim OP" },
    ],
    model: "4503145",
    vendor: "CTM Lyng",
    description: "NorLum Dim OP, 2-250W rotary dimmer",
    ota: true,

    extend: [
        identify(),
        light(#{ configure_reporting: true, power_on_behavior: true, effect: false }),
    ],
});
