package os.a.harness

import android.app.Application
import os.a.harness.link.Phone

class HarnessApp : Application() {
    val phone by lazy(LazyThreadSafetyMode.NONE) { Phone(this) }
}
