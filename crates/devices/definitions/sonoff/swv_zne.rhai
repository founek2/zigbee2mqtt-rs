// SONOFF SWV-ZNE — Zigbee smart water valve (without flow meter; white label SWV-ZNU)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The settings,
// plans, schedule status and history are native (`vendors/sonoff/irrigation/`); genTime read
// requests get DST start / end 0 (`swvznGenTimeCompatResponse`).

import "local";

device(#{
    zigbee_model: ["SWV-ZNE", "SWV-ZNU"],
    model: "SWV-ZNE",
    vendor: "SONOFF",
    description: "Zigbee smart water valve",
    white_label: [#{ vendor: "SONOFF", model: "SWV-ZNU", fingerprint: [#{ model_id: "SWV-ZNU" }] }],
    // imageType is duplicated with MINI-ZBRBS
    ota: #{ model_id: "SWV-ZFE" },

    extend: [
        custom_cluster(sonoff::CLUSTER, 0xfc11, #{
            childLock: #{ id: 0x0000, type: "boolean", write: true },
            realTimeIrrigationDuration: #{ id: 0x5006, type: "uint32" },
            realTimeIrrigationVolume: #{ id: 0x5007, type: "uint32" },
            rainDelayEndDatetime: #{ id: 0x5014, type: "uint32" },
            hourIrrigationDuration: #{ id: 0x501c, type: "uint32" },
            manualDefaultSettings: #{ id: 0x501d, type: "array", write: true },
            seasonalWateringAdjustment: #{ id: 0x501e, type: "array", write: true },
            irrigationScheduleStatus: #{ id: 0x501f, type: "array" },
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
        sonoff::manual_default_settings(#{ has_flow_meter: false }),
        sonoff::irrigation_plan_settings_and_report(#{ has_flow_meter: false }),
        sonoff::irrigation_plan_remove(#{}),
        sonoff::irrigation_schedule_status(#{ has_flow_meter: false }),
        sonoff::rain_delay(),
        sonoff::rain_delay_end_datetime(),
        sonoff::seasonal_watering_adjustment(),
        without_from_zigbee(local::ewelink_numeric(#{
            name: "real_time_irrigation_duration",
            attribute: "realTimeIrrigationDuration",
            description: "Real-time irrigation duration",
            unit: "min",
        })),
        extend(local::big_endian("real_time_irrigation_duration", "realTimeIrrigationDuration")),
        local::ewelink_numeric(#{
            name: "hour_irrigation_duration",
            attribute: "hourIrrigationDuration",
            description: "Hourly irrigation duration",
            unit: "min",
        }),
        sonoff::read_swvzf_record(#{ has_flow_meter: false }),
    ],

    // herdsman logs failures and carries on
    configure: [
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 })),
    ],
});
