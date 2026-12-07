// J.XUAN SPZ01 — plug
// Port of the zigbee-herdsman-converters definition (src/devices/jxuan.ts, "SPZ01").

device(#{
    zigbee_model: ["00090bdc"],
    model: "SPZ01",
    vendor: "J.XUAN",
    description: "plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::power_outage_memory().with_access(access::STATE_SET),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering()],
    to_zigbee: [tz::on_off(), #{ key: ["power_outage_memory"],
           convert_set: |key, value, meta| #{
               actions: [zcl::write("genOnOff", 8192, "uint8", if on_off(value) == "ON" { 1 } else { 0 })],
               state: #{ power_outage_memory: value },
           } }],

    extend: [
        custom_cluster("genOnOff", 6, #{ "powerOutageMemory": #{ id: 8192, type: 32 } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
    ],
});
