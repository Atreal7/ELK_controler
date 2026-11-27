# Lasers

To note is that I belive these commands are based of laser/ir operation but my device does not support these features so I have no details on what these do.




## Change Laser 
### To execute
The laser is an integer but also i cannot figure out where this is caleld from so it could possible be a unreleased/unused feature  
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x5|
|2|0x5|
|3|0x1|
|4|The laser (default 0)|
|5|-0x1|
|6|-0x1|
|7|0x1|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeLaser(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 5, 5, 1, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_LASER_LASER, 0), -1, -1, 16, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    
## Change Laser mode 
@todo Probably to do with ir operation
### To execute
Send a byte packet 
|  Index | Data |
|--------|-------| 
|0|0x7E|
|1|0x5|
|2|0x3|
|3|The lamp mode (default 2)|
|4|-0x1|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeLaserMode(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 5, 3, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_LASER_LAMP_MODE, 1), 8, -1, -1, -1, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    
## Change Laser speed 
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x4|
|2|0x2|
|3|The lamp speed (default 0)|
|4|0x4|
|5|-0x1|
|6|-0x1|
|7|-0x1|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeLaserSpeed(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 4, 2, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_LASER_LAMP_SPEED, 0), 4, -1, -1, -1, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  