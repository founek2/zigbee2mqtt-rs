// OSRAM AC10691 — Smart+ plug
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC10691").

device(#{
    zigbee_model: ["Plug Z3"],
    model: "AC10691",
    vendor: "OSRAM",
    description: "Smart+ plug",
    white_label: [
        #{ vendor: "LEDVANCE", model: "AC10691" },
    ],
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
