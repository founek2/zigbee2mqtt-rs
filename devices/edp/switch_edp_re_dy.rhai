// EDP SWITCH EDP RE:DY — re:dy switch
// Port of the zigbee-herdsman-converters definition (src/devices/edp.ts, "SWITCH EDP RE:DY").

device(#{
    zigbee_model: ["ZB-RelayControl-1.0.0"],
    model: "SWITCH EDP RE:DY",
    vendor: "EDP",
    description: "re:dy switch",

    extend: [
        on_off(),
    ],
});
