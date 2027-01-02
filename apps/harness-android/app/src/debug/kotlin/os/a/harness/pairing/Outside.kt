package os.a.harness.pairing

import android.content.Intent

fun linkFrom(intent: Intent): String? =
    intent.takeIf { it.action == Intent.ACTION_VIEW }?.dataString
