// CTM Lyng mTouch_Bryter — mTouch Bryter OP, 3 channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mTouch_Bryter").

device(#{
    zigbee_model: ["mTouch Bryter"],
    model: "mTouch_Bryter",
    vendor: "CTM Lyng",
    description: "mTouch Bryter OP, 3 channel switch",

    exposes: [
        e::battery(),
        e::temperature(),
        e::action(["recall_1", "recall_2", "recall_3", "on", "off", "toggle", "brightness_move_down", "brightness_move_up", "brightness_stop"]),
        e::numeric("group_id", access::STATE).with_description("The device sends commands with this group ID. Put dvices in this group to control them."),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_toggle(), fz::command_move(), fz::command_stop(), #{ cluster: "ctmGroupConfig", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = #{}; if msg.data.groupId != () { result.group_id = msg.data.groupId; } result } }],

    extend: [
        custom_cluster("ctmGroupConfig", 65191, #{ "groupId": #{ id: 0, type: 33, manufacturer_code: 4919 } }, #{ manufacturer_code: 4919 }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 600, 3600, 100, #{ endpoint: 1 }),
        zcl::read("ctmGroupConfig", ["groupId"], #{ manufacturer_code: 4919, endpoint: 1 }),
    ],
});
