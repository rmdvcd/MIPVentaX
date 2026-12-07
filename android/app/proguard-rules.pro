# Reglas ProGuard / R8 para UniFFI (cu.mipventax.core) y JNA (FFI-06, DIS-02).
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-dontwarn com.sun.jna.**
-dontwarn java.awt.**

-keep class cu.mipventax.core.** { *; }
-keepclassmembers class cu.mipventax.core.** { *; }
-keep class cu.mipventax.android.datos.** { *; }
