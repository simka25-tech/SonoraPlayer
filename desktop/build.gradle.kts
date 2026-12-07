import org.jetbrains.compose.desktop.application.dsl.TargetFormat

plugins {
    kotlin("jvm") version "2.1.0"
    kotlin("plugin.compose") version "2.1.0"
    kotlin("plugin.serialization") version "2.1.0"
    id("org.jetbrains.compose") version "1.7.3"
}

group = "com.sonora"
version = "1.2.0"

// Путь к проекту содержит кириллицу — jpackage и WiX с ней не дружат,
// поэтому сборка идёт в каталог с латинским путём.
System.getenv("SONORA_BUILD_DIR")?.let { layout.buildDirectory.set(file(it)) }

kotlin {
    jvmToolchain(21)
}

val fx = "21.0.7"

// JavaFX публикуется отдельно под каждую ОС — выбираем классификатор текущей системы.
val osName = System.getProperty("os.name").lowercase()
val isWindows = osName.startsWith("windows")
val isMac = osName.contains("mac")
val fxPlatform = when {
    isWindows -> "win"
    isMac -> if (System.getProperty("os.arch") == "aarch64") "mac-aarch64" else "mac"
    else -> if (System.getProperty("os.arch") == "aarch64") "linux-aarch64" else "linux"
}

dependencies {
    implementation(compose.desktop.currentOs)
    implementation(compose.material3)
    implementation(compose.materialIconsExtended)
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-swing:1.9.0")
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.7.3")
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
    implementation("io.coil-kt.coil3:coil-compose:3.0.4")
    implementation("io.coil-kt.coil3:coil-network-okhttp:3.0.4")
    // Аудио: JavaFX Media (MP3/AAC, потоковое воспроизведение по HTTP, перемотка, скорость).
    implementation("org.openjfx:javafx-base:$fx:$fxPlatform")
    implementation("org.openjfx:javafx-graphics:$fx:$fxPlatform")
    implementation("org.openjfx:javafx-media:$fx:$fxPlatform")
    // Медиаклавиши и тёмный заголовок окна Windows.
    implementation("net.java.dev.jna:jna:5.15.0")
    implementation("net.java.dev.jna:jna-platform:5.15.0")
}

compose.desktop {
    application {
        mainClass = "com.sonora.player.MainKt"
        jvmArgs += listOf("-Dfile.encoding=UTF-8", "-Xmx512m")
        nativeDistributions {
            targetFormats(TargetFormat.Msi, TargetFormat.Deb, TargetFormat.Rpm)
            packageName = "Sonora"
            packageVersion = "1.2.0"
            description = "Sonora music player"
            vendor = "Sonora"
            // Только нужные модули JDK — дистрибутив получается в разы меньше.
            modules("java.instrument", "jdk.jfr", "jdk.unsupported", "jdk.crypto.ec", "java.naming", "java.net.http", "jdk.httpserver")
            linux {
                packageName = "sonora"
                appCategory = "AudioVideo"
                menuGroup = "AudioVideo;Audio;Player"
                iconFile.set(project.file("icon.png"))
            }
            windows {
                menuGroup = "Sonora"
                shortcut = true
                dirChooser = true
                perUserInstall = true
                upgradeUuid = "6f1d3c52-9a4e-4f0b-8f2a-5b1c7e9d2a41"
                // jpackage портит кириллицу в путях, поэтому значок кладём рядом со сборкой.
                if (isWindows) {
                    val icon = layout.buildDirectory.file("icon.ico").get().asFile
                    icon.parentFile.mkdirs()
                    project.file("icon.ico").copyTo(icon, overwrite = true)
                    iconFile.set(icon)
                }
            }
        }
    }
}

// Скриншоты экранов без окна: ./gradlew renderPreview
tasks.register<JavaExec>("renderPreview") {
    classpath = sourceSets["test"].runtimeClasspath
    mainClass.set("com.sonora.player.PreviewKt")
    args(layout.buildDirectory.dir("screenshots").get().asFile.absolutePath)
    environment("XDG_DATA_HOME", layout.buildDirectory.dir("preview-data").get().asFile.absolutePath)
    systemProperty("prism.order", "sw")
}
