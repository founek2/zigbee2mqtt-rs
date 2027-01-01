# MT (Z-Stack)

Texas Instruments' "Monitor and Test" protocol, which the Z-Stack coordinator firmware ("ZNP") speaks. The
frames and messages are in [`crates/znp`](../../znp/), which the Z-Stack adapter uses too.

Source: [Z-Stack Monitor and Test API](https://software-dl.ti.com/simplelink/esd/simplelink_cc13x2_26x2_sdk/5.20.00.52/exports/docs/zigbee/Z-Stack%20Monitor%20and%20Test%20API.pdf)
(SWRA198, revision 1.178). Code: `src/znp/`.

## Frames

```
0xFE | length (1) | cmd0 (1) | cmd1 (1) | data (0 to 250) | FCS (1)
```

The FCS is the XOR of everything between 0xFE and itself. `cmd0` holds the type in its upper 3 bits and the
subsystem in the lower 5; `cmd1` is the command. Numbers are little endian.

| Type | `cmd0` | Meaning |
|---|---|---|
| SREQ | 0x20 | a request, answered at once |
| AREQ | 0x40 | a message without an answer: a reset, or an indication of the stick |
| SRSP | 0x60 | the answer, with the subsystem and command of its request |

Subsystems used here: 1 SYS, 4 AF, 5 ZDO, 7 UTIL, 15 APP_CNF. A request the stick doesn't know is answered by
subsystem 0: error 2 (invalid command) with the two command bytes.

The answer to a request only says that the stick accepted it. What came of it follows as an indication.

## Non-volatile memory

Z-Stack is configured by writing items of its memory, so most of starting, backing up and restoring is
`SYS_OSAL_NV_READ` and `SYS_OSAL_NV_WRITE`. A read returns at most 240 bytes; longer items are read in parts.

| Item | Behaviour |
|---|---|
| `STARTUP_OPTION` (0x0003) | a reset with the clear bits set forgets the network or the configuration |
| `CHANLIST`, `PANID`, `EXTENDED_PAN_ID`, `PRECFGKEY`, `LOGICAL_TYPE` | what the next network is formed from |
| `EXTADDR` (0x0001) | the IEEE address; a written one is used after the next reset |
| `NIB` (0x0021) | the state of the network layer, made from the stored network |
| `NWK_ACTIVE_KEY_INFO` (0x003A) | the network key and its number |
| `NWK_ALTERN_KEY_INFO` (0x003B) | the same key again, unless the host writes another |
| `TCLK_SEED` (0x0101) | the seed of the trust center's link keys |
| the security material table | the frame counter. An extended item (`SYS_NV_READ`) in 3.x.0, item 0x0075 in 3.0.x |
| the device tables: address manager, security manager (`APS_LINK_KEY_TABLE`, 0x004C), APS link key data, TCLK | empty on a new stick and after the state is cleared: 16 address manager entries and 8 of each other table, as extended items in 3.x.0 (table ids 0x0001, 0x0006, 0x0004) and as items in 3.0.x (0x0023, 0x0201 on, 0x0111 on). Stored as written: the simulated devices aren't entered in them |

The NIB, the active key, the seed and the security material read and write the network itself: a restore is done by
writing them. Items the simulator doesn't know are stored and read back.

The NIB is a C structure, so its layout depends on the compiler. In 3.x.0 (CC2652) numbers start at even
offsets and it has 116 bytes; in 3.0.x (CC2531) it is packed into 110.

## Starting

| Request | What happens |
|---|---|
| `SYS_RESET_REQ` | the indication `SYS_RESET_IND` with the version |
| `ZDO_STARTUP_FROM_APP` | 0: the stored network is resumed, with a state change to 9 (coordinator). 2: there is none |
| `APP_CNF_BDB_START_COMMISSIONING`, mode 4 | forms a network: state changes to 8 (starting) and 9, then the commissioning notification |
| `AF_REGISTER` | an endpoint. A second one with the same number gets 0xB8 |
| `ZDO_EXT_FIND_GROUP` | 0 and the group if the endpoint is in it, else 1 |
| `ZDO_EXT_ADD_GROUP` | puts a registered endpoint into a group. 1 if it is in it already |

## Joining

`ZDO_MGMT_PERMIT_JOIN_REQ` opens the stick (address 0), one router, or everybody (0xFFFC). For a device that
joins the host gets `ZDO_TC_DEV_IND`, then `ZDO_END_DEVICE_ANNCE_IND`.

`APP_CNF_BDB_SET_TC_REQUIRE_KEY_EXCHANGE` lets only Zigbee 3.0 devices stay: one that doesn't ask for its own
link key is removed after 300 ms here. `APP_CNF_BDB_ADD_INSTALLCODE` takes the code with its CRC (format 1) or the
key derived from it (format 2).

## Messages

`AF_DATA_REQUEST_EXT` addresses a group (mode 1), a network address (2), an IEEE address (3) or a broadcast (15).
Its answer is 0x02 if the source endpoint isn't registered. The outcome is `AF_DATA_CONFIRM`:

| Status | Meaning |
|---|---|
| 0x00 | acknowledged, or sent to a group |
| 0xE9 | no acknowledgement |
| 0xF0 | a sleeping device didn't ask for the frame in time |
| 0xE1 | the air is busy |

ZDO requests go out with `ZDO_SEND_DATA`. After `ZDO_MSG_CB_REGISTER` with the cluster 0xFFFF every ZDO message
arrives as `ZDO_MSG_CB_INCOMING`. Other messages arrive as `AF_INCOMING_MSG`.

A group message reaches the host only if one of the stick's endpoints is in the group (`ZDO_EXT_ADD_GROUP`). The
document gives that request a name of 16 bytes; the simulator takes what zigbee-herdsman sends, a length and as
many bytes.

## Left out

`AF_INTER_PAN_CTL` fails, as on a firmware built without inter-PAN, so there is no Touchlink. Also missing: messages
longer than one request (`AF_DATA_STORE`, `AF_DATA_RETRIEVE`), source routing, Green Power and Z-Stack 1.2.
