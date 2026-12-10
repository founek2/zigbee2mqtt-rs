// Develco SBTZB-110 — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SBTZB-110").

device(#{
    zigbee_model: ["SBTZB-110"],
    model: "SBTZB-110",
    vendor: "Develco",
    description: "Smart button",
    ota: true,
    endpoints: #{ "default": 32 },

    exposes: [
        e::action(["single"]),
    ],

    from_zigbee: [fz::ewelink_action()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        battery(#{ voltage_to_percentage: #{ min: 2200, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 32 }),
        zcl::bind("genIdentify", #{ endpoint: 32 }),
    ],
});
