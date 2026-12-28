// SONOFF SWV-ZF2 — Zigbee dual-channel smart water valve
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The settings,
// plans, schedule status and history are native (`vendors/sonoff/irrigation/`); genTime read
// requests get DST start / end 0 (`swvznGenTimeCompatResponse`). Unlike the single-channel
// valves, herdsman reads the real-time / hourly values without the byte swap.

import "local";

device(#{
    zigbee_model: ["SWV-ZF2"],
    model: "SWV-ZF2",
    vendor: "SONOFF",
    description: "Zigbee dual-channel smart water valve",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        without_from_zigbee(numeric(#{
            name: "flow",
            cluster: "msFlowMeasurement",
            attribute: "measuredValue",
            description: "Shared measured water flow across both outlets",
            unit: "m³/h",
            access: "STATE",
            reporting: #{ min: 10, max: 3600, change: 1 },
        })),
        extend(#{ from_zigbee: [#{
            cluster: "msFlowMeasurement",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if msg.endpoint != 1 || !("measuredValue" in msg.data) { return (); }
                // Null reports interleave with measured values; do not turn unknown flow into zero.
                let v = msg.data.measuredValue;
                let ok = is_number(v) && v >= 0 && v < 0xffff;
                #{ flow: if ok { v / 10.0 } else { () } }
            },
        }] }),
        custom_cluster(sonoff::CLUSTER, 0xfc11, #{
            childLock: #{ id: 0x0000, type: "boolean", write: true },
            realTimeIrrigationDuration: #{ id: 0x5006, type: "uint32" },
            realTimeIrrigationVolume: #{ id: 0x5007, type: "uint32" },
            valveAbnormalState: #{ id: 0x500c, type: "uint8" },
            rainDelayEndDatetime: #{ id: 0x5014, type: "uint32" },
            hourIrrigationVolume: #{ id: 0x501b, type: "uint32" },
            hourIrrigationDuration: #{ id: 0x501c, type: "uint32" },
            manualDefaultSettings: #{ id: 0x501d, type: "array", write: true },
            seasonalWateringAdjustment: #{ id: 0x501e, type: "array", write: true },
            irrigationScheduleStatus: #{ id: 0x501f, type: "array" },
            valveAlarmSettings: #{ id: 0x5020, type: "array", write: true },
            unitOfWaterFlow: #{ id: 0x5021, type: "uint8", write: true },
        }, #{
            commands: #{
                readRecord: #{ id: 0x00, parameters: [#{ name: "data", type: "list_uint8" }] },
                irrigationPlanSettings: #{ id: 0x06, parameters: [#{ name: "data", type: "list_uint8" }] },
                irrigationPlanRemove: #{ id: 0x07, parameters: [#{ name: "data", type: "list_uint8" }] },
                rainDelay: #{ id: 0x08, parameters: [#{ name: "data", type: "list_uint8" }] },
            },
            commands_response: #{
                irrigationPlanReport: #{ id: 0x09, parameters: [#{ name: "data", type: "list_uint8" }] },
                irrigationPlanRemovedReport: #{ id: 0x0a, parameters: [#{ name: "data", type: "list_uint8" }] },
            },
        }),
        battery(),
        on_off(#{
            endpoint_names: ["1", "2"],
            power_on_behavior: false,
            skip_duplicate_transaction: true,
            configure_reporting: false,
        }),
        bind_cluster("genPollCtrl"),
        sonoff::swvzn_gen_time_compat_response(),
        binary(#{
            name: "child_lock",
            cluster: sonoff::CLUSTER,
            attribute: "childLock",
            description: "Enables/disables physical input on the device",
            value_on: ["LOCK", 0x01],
            value_off: ["UNLOCK", 0x00],
            entity_category: "config",
        }),
        sonoff::valve_abnormal_state(#{ dual_channel: true }),
        sonoff::water_flow_unit(),
        sonoff::manual_default_settings(#{ has_flow_meter: true }),
        sonoff::irrigation_plan_settings_and_report(#{ has_flow_meter: true, endpoint_names: ["1", "2"] }),
        sonoff::irrigation_plan_remove(#{ endpoint_names: ["1", "2"] }),
        sonoff::irrigation_plan_removed_report(#{ endpoint_names: ["1", "2"] }),
        sonoff::irrigation_schedule_status(#{ has_flow_meter: true, endpoint_names: ["1", "2"] }),
        sonoff::rain_delay(),
        sonoff::rain_delay_end_datetime(),
        sonoff::seasonal_watering_adjustment(),
        sonoff::valve_alarm_settings(),
        local::ewelink_numeric(#{
            name: "real_time_irrigation_duration",
            attribute: "realTimeIrrigationDuration",
            description: "Real-time irrigation duration",
            unit: "min",
            endpoint_names: ["1", "2"],
        }),
        local::ewelink_numeric(#{
            name: "real_time_irrigation_volume",
            attribute: "realTimeIrrigationVolume",
            description: "The amount of water irrigated in real time",
            unit: "L",
        }),
        local::ewelink_numeric(#{
            name: "hour_irrigation_duration",
            attribute: "hourIrrigationDuration",
            description: "Hourly irrigation duration",
            unit: "min",
            endpoint_names: ["1", "2"],
        }),
        local::ewelink_numeric(#{
            name: "hour_irrigation_volume",
            attribute: "hourIrrigationVolume",
            description: "Hourly irrigation volume",
            unit: "L",
        }),
        sonoff::read_swvzf_record(#{ has_flow_meter: true, dual_channel: true }),
    ],

    // herdsman logs failures (and missing endpoints) and carries on
    configure: [
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 })),
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 2 })),
        zcl::optional(zcl::read("genOnOff", ["onOff"], #{ endpoint: 2 })),
        zcl::optional(zcl::read(sonoff::CLUSTER, ["valveAbnormalState"], #{ endpoint: 1 })),
        sonoff::if_firmware("1.0.9", #{ type: "higher" }, [
            zcl::optional(zcl::read(sonoff::CLUSTER, ["unitOfWaterFlow"], #{ endpoint: 1 })),
        ]),
    ],
});
