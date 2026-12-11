// fzLocal.sunricher_switch2801K2 / sunricher_switch2801K4 (src/devices/sunricher.ts): the actions
// of Sunricher's Green Power switches from a lookup of command IDs. Scripts use it with
// `import "green_power";` as `green_power::converter(#{ "33": "press_on", .. })`.

fn converter(lookup) {
    #{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            let action = lookup.get(`${id}`);
            if action == () {
                log_error(`Sunricher: missing command '${id}'`);
                return ();
            }
            #{ action: action }
        } }
}
