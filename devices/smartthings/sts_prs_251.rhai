// SmartThings STS-PRS-251 — Arrival sensor
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STS-PRS-251").

import "local";

device(#{
    zigbee_model: ["tagv4"],
    model: "STS-PRS-251",
    vendor: "SmartThings",
    description: "Arrival sensor",

    exposes: [
        e::battery(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::action(["identify"]),
        e::enum_("beep", access::SET, ["2", "5", "10", "15", "30"]).with_description("Trigger beep for x seconds"),
    ],

    from_zigbee: [local::fz_presence("genBinaryInput", ["attributeReport", "readResponse"]), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::identify()],
    to_zigbee: [#{ key: ["beep"], convert_set: |key, value, meta| #{ actions: [zcl::command("genIdentify", "identify", #{ identifytime: value })] } }],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genBinaryInput", "presentValue", 10, 60, 1, #{ endpoint: 1 }),
    ],
});
