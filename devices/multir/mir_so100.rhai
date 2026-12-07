// MultIR MIR-SO100 — SOS Button
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-SO100").

device(#{
    zigbee_model: ["MIR-SO100"],
    model: "MIR-SO100",
    vendor: "MultIR",
    description: "SOS Button",

    exposes: [
        e::action(["single", "double", "hold"]),
    ],

    from_zigbee: [#{ cluster: "ssIasZone", types: ["raw"],
           convert: |msg, meta| {
               let action = if msg.data.raw.len() > 3 { switch msg.data.raw[3] { 0 => "single", 1 => "double", 128 => "hold" } } else { () };
               if action == () { () } else { #{ action: action } }
           } }],

    extend: [
        battery(),
    ],
});
