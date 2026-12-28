// SONOFF SWV-ZFE — Zigbee smart water valve (with flow meter; white label SWV-ZFU)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The settings,
// plans, schedule status and history are native (`vendors/sonoff/irrigation/`); genTime read
// requests get DST start / end 0 (`swvznGenTimeCompatResponse`).

import "local";

device(#{
    zigbee_model: ["SWV-ZFE", "SWV-ZFU"],
    model: "SWV-ZFE",
    vendor: "SONOFF",
    description: "Zigbee smart water valve",
    white_label: [#{ vendor: "SONOFF", model: "SWV-ZFU", fingerprint: [#{ model_id: "SWV-ZFU" }] }],
    // imageType is duplicated with MINI-ZBRBS
    ota: #{ model_id: "SWV-ZFE" },

    extend: [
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
            },
        }),
        battery(),
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: false }),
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
        sonoff::valve_abnormal_state(#{}),
        sonoff::water_flow_unit(),
        sonoff::manual_default_settings(#{ has_flow_meter: true }),
        sonoff::irrigation_plan_settings_and_report(#{ has_flow_meter: true }),
        sonoff::irrigation_plan_remove(#{}),
        sonoff::irrigation_schedule_status(#{ has_flow_meter: true }),
        sonoff::rain_delay(),
        sonoff::rain_delay_end_datetime(),
        sonoff::seasonal_watering_adjustment(),
        sonoff::valve_alarm_settings(),
        without_from_zigbee(local::ewelink_numeric(#{
            name: "real_time_irrigation_duration",
            attribute: "realTimeIrrigationDuration",
            description: "Real-time irrigation duration",
            unit: "min",
        })),
        extend(local::big_endian("real_time_irrigation_duration", "realTimeIrrigationDuration")),
        without_from_zigbee(local::ewelink_numeric(#{
            name: "real_time_irrigation_volume",
            attribute: "realTimeIrrigationVolume",
            description: "The amount of water irrigated in real time",
            unit: "L",
        })),
        extend(local::big_endian("real_time_irrigation_volume", "realTimeIrrigationVolume")),
        local::ewelink_numeric(#{
            name: "hour_irrigation_duration",
            attribute: "hourIrrigationDuration",
            description: "Hourly irrigation duration",
            unit: "min",
        }),
        local::ewelink_numeric(#{
            name: "hour_irrigation_volume",
            attribute: "hourIrrigationVolume",
            description: "Hourly irrigation volume",
            unit: "L",
        }),
        sonoff::read_swvzf_record(#{ has_flow_meter: true }),
    ],

    // herdsman logs failures and carries on
    configure: [
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 })),
        sonoff::if_firmware("1.1.0", #{ type: "higher" }, [
            zcl::optional(zcl::read(sonoff::CLUSTER, ["unitOfWaterFlow"], #{ endpoint: 1 })),
        ]),
    ],
});
