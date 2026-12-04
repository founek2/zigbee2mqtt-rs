// SONOFF SWV-ZFE — Zigbee smart water valve (with flow meter; white label SWV-ZFU)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The settings,
// plans, schedule status and history are native (`vendors/sonoff/irrigation/`); genTime read
// requests get DST start / end 0 (`swvznGenTimeCompatResponse`).

// bigEndianNumericFzConvert: the attribute arrives byte swapped
fn big_endian(name, attribute) {
    #{ from_zigbee: [#{
        cluster: sonoff::CLUSTER,
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            let v = msg.data[attribute];
            if type_of(v) == "()" { return (); }
            let r = #{};
            r[name] = ((v & 0xff) << 24) | ((v & 0xff00) << 8) | ((v >> 8) & 0xff00) | ((v >> 24) & 0xff);
            r
        },
    }] }
}

fn ewelink_numeric(m) {
    m.cluster = sonoff::CLUSTER;
    m.access = "STATE_GET";
    numeric(m)
}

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
            childLock: #{ id: 0x0000, type: "boolean" },
            realTimeIrrigationDuration: #{ id: 0x5006, type: "uint32" },
            realTimeIrrigationVolume: #{ id: 0x5007, type: "uint32" },
            valveAbnormalState: #{ id: 0x500c, type: "uint8" },
            rainDelayEndDatetime: #{ id: 0x5014, type: "uint32" },
            hourIrrigationVolume: #{ id: 0x501b, type: "uint32" },
            hourIrrigationDuration: #{ id: 0x501c, type: "uint32" },
            manualDefaultSettings: #{ id: 0x501d, type: "array" },
            seasonalWateringAdjustment: #{ id: 0x501e, type: "array" },
            irrigationScheduleStatus: #{ id: 0x501f, type: "array" },
            valveAlarmSettings: #{ id: 0x5020, type: "array" },
            unitOfWaterFlow: #{ id: 0x5021, type: "uint8" },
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
        without_from_zigbee(ewelink_numeric(#{
            name: "real_time_irrigation_duration",
            attribute: "realTimeIrrigationDuration",
            description: "Real-time irrigation duration",
            unit: "min",
        })),
        extend(big_endian("real_time_irrigation_duration", "realTimeIrrigationDuration")),
        without_from_zigbee(ewelink_numeric(#{
            name: "real_time_irrigation_volume",
            attribute: "realTimeIrrigationVolume",
            description: "The amount of water irrigated in real time",
            unit: "L",
        })),
        extend(big_endian("real_time_irrigation_volume", "realTimeIrrigationVolume")),
        ewelink_numeric(#{
            name: "hour_irrigation_duration",
            attribute: "hourIrrigationDuration",
            description: "Hourly irrigation duration",
            unit: "min",
        }),
        ewelink_numeric(#{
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
