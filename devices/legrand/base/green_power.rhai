// fzLegrand.greenpower (src/lib/legrand.ts): the actions of Legrand's Green Power switches.
// Scripts use it with `import "green_power";` as `green_power::converter()`.

fn action(id) {
    switch id {
        16 => "home_arrival", 17 => "home_departure", 18 => "daytime_day", 19 => "daytime_night",
        20 => "press_1", 21 => "press_2", 22 => "press_3", 23 => "press_4",
        34 => "press_once", 32 => "press_twice",
        51 => "down_hold", 52 => "stop", 53 => "up", 54 => "down", 55 => "up_hold",
    }
}

fn converter() {
    #{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            let action = action(id);
            if action == () {
                log_error(`Legrand GreenPower: missing command '${id}'`);
                return ();
            }
            #{ action: action }
        } }
}
