// TCL P2-WT — Water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/tcl.ts, "P2-WT").

device(#{
    zigbee_model: ["P2-WT"],
    model: "P2-WT",
    vendor: "TCL",
    description: "Water leak detector",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
