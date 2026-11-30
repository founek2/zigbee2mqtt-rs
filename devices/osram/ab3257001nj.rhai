// OSRAM AB3257001NJ — Smart+ plug
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AB3257001NJ").

device(#{
    zigbee_model: ["Plug 01"],
    model: "AB3257001NJ",
    vendor: "OSRAM",
    description: "Smart+ plug",
    white_label: [
        #{ vendor: "LEDVANCE", model: "AB3257001NJ" },
        #{ vendor: "LEDVANCE", model: "AC03360" },
    ],
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
