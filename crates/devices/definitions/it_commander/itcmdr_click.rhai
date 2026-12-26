// IT Commander ITCMDR_Click — Button
// Port of the zigbee-herdsman-converters definition (src/devices/ITCommander.ts, "ITCMDR_Click").

device(#{
    zigbee_model: ["ITCMDR_Click"],
    model: "ITCMDR_Click",
    vendor: "IT Commander",
    description: "Button",

    exposes: [
        e::action(["single", "double", "triple", "hold", "release", "many"]),
        e::battery(),
        e::voltage(),
    ],

    from_zigbee: [
                #{ cluster: "genMultistateInput", types: ["readResponse", "attributeReport"],
                   convert: |msg, meta| {
                       // No presentValue means no button press; otherwise the lookup below would fall through to "many"
                       let clicks = msg.data.presentValue;
                       if clicks == () { return (); }
                       let lookup = #{ "0": "hold", "1": "single", "2": "double", "3": "triple", "4": "quadruple", "255": "release" };
                       #{ action: lookup[`${clicks}`] ?? "many" }
                   } },
        fz::battery(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
                // `device.endpoints.forEach(async (ep) => ..)` is not awaited: a failed bind does not fail
                // the configure
                zcl::computed(|meta| meta.device.endpoints.map(|ep| zcl::optional(zcl::bind("genMultistateInput", #{ endpoint: ep.id })))),
    ],
});
