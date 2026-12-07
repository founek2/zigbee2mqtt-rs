// Develco SMRZB-332 — Smart relay DIN
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SMRZB-332").

device(#{
    zigbee_model: ["SMRZB-332"],
    model: "SMRZB-332",
    vendor: "Develco",
    description: "Smart relay DIN",
    endpoints: #{ "default": 2 },

    exposes: [
        e::power(),
        e::energy(),
        e::switch_(),
    ],

    from_zigbee: [fz::on_off(), #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.currentSummDelivered != 0 { fz::metering().convert(msg, meta) } else { () } }],
    to_zigbee: [tz::on_off()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
    ],

    configure: [
        zcl::bind("seMetering", #{ endpoint: 2 }),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, #{ endpoint: 2 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 2 }),
    ],
});
