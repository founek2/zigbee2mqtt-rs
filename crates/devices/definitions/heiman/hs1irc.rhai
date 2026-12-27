// Heiman HS1IRC — Smart IR Control
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1IRC").

import "ir_remote";

device(#{
    fingerprint: [#{ model_id: "IRControl-EM", manufacturer_name: "HEIMAN" }],
    model: "HS1IRC",
    vendor: "Heiman",
    description: "Smart IR Control",

    extend: [ir_remote::custom_cluster()],

    exposes: [e::battery()],

    from_zigbee: [fz::battery(), ir_remote::fz()],
    to_zigbee: [ir_remote::tz()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("heimanSpecificInfraRedRemote", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
