// Aqara LLKZMK11LM — Dual relay module
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.relay.c2acn01").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.relay.c2acn01"],
    model: "LLKZMK11LM",
    vendor: "Aqara",
    description: "Dual relay module",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::current(),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::power_outage_count().with_description("Number of power outages"),
        e::power_outage_memory(),
        e::binary("interlock", access::STATE_SET, true, false).with_description("Enabling prevents both relais being on at the same time"),
    ],

    from_zigbee: [lumi::fz_basic(), lumi::fz_power(), fz::on_off(), lumi::fz_basic_raw()],
    to_zigbee: [tz::on_off(), lumi::tz_interlock(), lumi::tz_power(), lumi::tz_switch_power_outage_memory()],

    extend: [lumi::zigbee_ota(), force_power_source("Mains (single phase)")],
});
