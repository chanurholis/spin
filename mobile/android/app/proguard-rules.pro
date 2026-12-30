# JNA finds these by name, and the core calls back into them.
-dontwarn java.awt.*
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-keep class uniffi.spin_core.** { *; }
