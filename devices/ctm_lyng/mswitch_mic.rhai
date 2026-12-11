// CTM Lyng mSwitch_Mic — Mikrofon, alarm detection microphone
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mSwitch_Mic").

device(#{
    zigbee_model: ["Mikrofon"],
    model: "mSwitch_Mic",
    vendor: "CTM Lyng",
    description: "Mikrofon, alarm detection microphone",

    exposes: [
        e::temperature(),
        e::battery(),
        e::battery_low(),
        e::smoke(),
        e::action(["on", "off"]),
        e::numeric("group_id", access::STATE).with_description("The device sends commands with this group ID. Put devices in this group to control them."),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::command_on(), fz::command_off(), fz::ias_enroll(), fz::ias_smoke_alarm_1(), #{ cluster: "ctmGroupConfig", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = #{}; if msg.data.groupId != () { result.group_id = msg.data.groupId; } result } }],

    extend: [
        custom_cluster("ctmGroupConfig", 65191, #{ "groupId": #{ id: 0, type: 33, manufacturer_code: 4919 } }, #{ manufacturer_code: 4919 }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 600, 3600, 100, #{ endpoint: 1 }),
        zcl::read("ctmGroupConfig", ["groupId"], #{ manufacturer_code: 4919, endpoint: 1 }),
    ],
});
