// Immax 07752L — NEO smart internal double socket
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07752L").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_jak16dll" },
    ],
    model: "07752L",
    vendor: "Immax",
    description: "NEO smart internal double socket",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "current", "voltage", "energy"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 5 }),
        reporting::rms_current(#{ endpoint: 1, change: 50 }),
        reporting::active_power(#{ endpoint: 1, change: 10 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
