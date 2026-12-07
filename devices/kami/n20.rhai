// KAMI N20 — Contact sensor or motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/kami.ts, "N20").

device(#{
    zigbee_model: ["Z3ContactSensor"],
    model: "N20",
    vendor: "KAMI",
    description: "Contact sensor or motion sensor",

    exposes: [
        e::contact(),
        e::action(["motion"]),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["raw"], convert: |msg, meta| #{ contact: msg.data.raw.len() > 7 && msg.data.raw[7] == 0 } }, #{ cluster: "msOccupancySensing", types: ["raw"],
           convert: |msg, meta| if msg.data.raw.byte(7) == 1 { #{ action: "motion" } } else { () } }],
});
