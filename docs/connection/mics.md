# Mics
This is conencted to the music or mic based operation of lighting.
@todo actaully figure out what these do

## Set mic Eq mode
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x5|
|2|0x3|
|3|The eq mode, default is 0, + 128|
|4|0x4|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeExternalMicEqMode(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 5, 3, (byte) (intent.getIntExtra(Extras.BLUETOOTHLE_STREAMING_EXTERNAL_MIC_EQ_MODE, 0) + 128), 4, -1, -1, 0, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    
## Toggle mic
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x4|
|2|0x7|
|3|The state of what the mic should be set to (values 0 or 1)|
|4|-0x1|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeExternalMicOnOff(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 4, 7, intent.getBooleanExtra(Extras.BLUETOOTHLE_STREAMING_EXTERNAL_MIC_ON_OFF, false) ? (byte) 1 : (byte) 0, -1, -1, -1, 0, -17};
            this.isSendDatas1 = true;
            this.isSendDatas2 = false;
            Log.d("aaaaa", "打印当前发送的数据是" + Utils.bytes2hex(bArr));
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    
## Set mic sensitivity
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x4|
|2|0x6|
|3|The sensitivity (default 0)|
|4|-0x1|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeExternalMicSensitive(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 4, 6, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_STREAMING_EXTERNAL_MIC_SENSITIVE, 0), -1, -1, -1, 0, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```