# Connection details
My best attempt at understanding the connection to the device

## The sections
[Colors](colors.md)
[Laser](lasers.md)
[Mics](mics.md)
[Misc](misc.md)

## How the connection works

The products advertive themselves as a generic device under the name ELK-(some identifier). These identifiers from my reserch are not always the same but for example my is ELK-BLEDOB

Then any commands must be sent to the characterstic uuid 0000fff3-0000-1000-8000-00805f9b34fb (Untested on other devices) 

Or more spesificly:
```
Primary Service (Handle 0x0005)  
        /org/bluez/hci0/dev_BE_37_F6_01_2A_31/service0005  
        0000fff0-0000-1000-8000-00805f9b34fb  
        Public Key Open Credential (PKOC)  
Characteristic (Handle 0x000b)                                      <--This
        /org/bluez/hci0/dev_BE_37_F6_01_2A_31/service0005/char000b  
        0000fff3-0000-1000-8000-00805f9b34fb  
        FiRa Consortium  
```

From my best understanding the connection is 9 Bytes in this form
 
|  Index | Data |
|--------|-------|
|0 |0x7E (126)|
|1 |Command byte 1|
|2 |Command byte 2|
|3 |Anything from an argument or -0x1|
|4 |Anything from an argument or -0x1|
|5 |Anything from an argument or -0x1|
|6 |Anything from an argument or -0x1|
|7 |0x0|
|8 |-0x11|

This is anoyyingly not always the case all the time for example for changing to a single color byte 7 is 0x8 rather than 0x0.







    

    