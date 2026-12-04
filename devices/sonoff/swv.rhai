// SONOFF SWV — Zigbee smart water valve
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// `tzLocal.on_off_fixed_on_time` (native) comes before the `on_off` extend's converter, so it
// handles `state` / `on_time`: `on_time` is divided by 10 before `tz.on_off` multiplies it.
// The cyclic programs are native (`sonoff::cyclic_*_irrigation`): herdsman decodes them from the
// raw frame.

device(#{
    zigbee_model: ["SWV"],
    model: "SWV",
    vendor: "SONOFF",
    description: "Zigbee smart water valve",
    ota: true,
    // fz.flow
    from_zigbee: [
        #{ cluster: "msFlowMeasurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               if msg.data.measuredValue == () { return (); }
               let r = #{};
               r[postfix_with_endpoint_name("flow", msg, meta)] = msg.data.measuredValue / 10.0;
               r
           } },
    ],
    to_zigbee: [sonoff::tz_on_off_fixed_on_time()],
    exposes: [e::numeric("flow", access::STATE).with_description("Current water flow").with_unit("m³/h")],
    extend: [
        battery(),
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: true }),
        sonoff::ewelink_cluster(),
        enum_lookup(#{
            name: "current_device_status",
            lookup: [["normal_state", 0], ["water_shortage", 1], ["water_leakage", 2], ["water_shortage & water_leakage", 3]],
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x500c, type: 0x20 },
            description: "The water valve is in normal state, water shortage or water leakage",
            access: "STATE_GET",
        }),
        binary(#{
            name: "auto_close_when_water_shortage",
            cluster: sonoff::CLUSTER,
            attribute: "lackWaterCloseValveTimeout",
            description: "Automatically shut down the water valve after the water shortage exceeds 30 minutes. Requires firmware version 1.0.4 or later!",
            value_off: ["DISABLE", 0],
            value_on: ["ENABLE", 30],
        }),
        sonoff::cyclic_timed_irrigation(),
        sonoff::cyclic_quantitative_irrigation(),
        numeric(#{
            name: "real_time_irrigation_duration",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x5006, type: "uint32" },
            description: "Duration of the last/current irrigation session",
            access: "STATE",
            unit: "s",
        }),
        numeric(#{
            name: "real_time_irrigation_volume",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x5007, type: "uint32" },
            description: "Volume of the last/current irrigation session",
            access: "STATE",
            unit: "L",
        }),
        numeric(#{
            name: "irrigation_start_time",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x500d, type: "uint32" },
            description: "Start time of the last/current irrigation session (Unix timestamp)",
            access: "STATE",
        }),
        numeric(#{
            name: "irrigation_end_time",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x500e, type: "uint32" },
            description: "End time of the last irrigation session (Unix timestamp)",
            access: "STATE",
        }),
        numeric(#{
            name: "daily_irrigation_volume",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x500f, type: "uint32" },
            description: "Total irrigation volume today",
            access: "STATE",
            unit: "L",
        }),
        binary(#{
            name: "valve_work_state",
            cluster: sonoff::CLUSTER,
            attribute: #{ id: 0x5010, type: "bool" },
            description: "Current valve work state, this turns on when a Cyclic timed or quantitative irrigation program is running, and turns off when the program is complete.",
            access: "STATE",
            value_on: ["working", 1],
            value_off: ["idle", 0],
        }),
    ],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("msFlowMeasurement", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 1 }),
        zcl::optional(zcl::read(sonoff::CLUSTER, [0x500c], #{ endpoint: 1 })),
        zcl::optional(zcl::read(sonoff::CLUSTER, [0x5011], #{ endpoint: 1 })),
    ],
});
