package os.a.harness.link

import android.content.Context
import android.os.Build
import android.provider.Settings

fun deviceName(context: Context): String =
    Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME)
        ?.takeIf(String::isNotBlank)
        ?: Build.MODEL
