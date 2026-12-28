import com.ricemath.helmholtz.kotlin.AncillaryTerm
import com.ricemath.helmholtz.kotlin.Component
import com.ricemath.helmholtz.kotlin.DeparturePair
import com.ricemath.helmholtz.kotlin.ErrorKind
import com.ricemath.helmholtz.kotlin.GaussTerm
import com.ricemath.helmholtz.kotlin.GergPair
import com.ricemath.helmholtz.kotlin.GergTerm
import com.ricemath.helmholtz.kotlin.HelmholtzException
import com.ricemath.helmholtz.kotlin.Ideal
import com.ricemath.helmholtz.kotlin.IdealPower
import com.ricemath.helmholtz.kotlin.LjPair
import com.ricemath.helmholtz.kotlin.Measured
import com.ricemath.helmholtz.kotlin.NonanalyticTerm
import com.ricemath.helmholtz.kotlin.PlanckEinstein
import com.ricemath.helmholtz.kotlin.PowerTerm
import com.ricemath.helmholtz.kotlin.PureCritical
import com.ricemath.helmholtz.kotlin.Reducing
import com.ricemath.helmholtz.kotlin.Residual
import com.ricemath.helmholtz.kotlin.Uncertain
import com.ricemath.helmholtz.kotlin.alpha0
import com.ricemath.helmholtz.kotlin.ancillaryLiquidDensity
import com.ricemath.helmholtz.kotlin.ancillaryLiquidDensityDt
import com.ricemath.helmholtz.kotlin.ancillaryPressure
import com.ricemath.helmholtz.kotlin.ancillaryPressureDt
import com.ricemath.helmholtz.kotlin.ancillaryVaporDensity
import com.ricemath.helmholtz.kotlin.ancillaryVaporDensityDt
import com.ricemath.helmholtz.kotlin.errorKind
import com.ricemath.helmholtz.kotlin.errorKindName
import com.ricemath.helmholtz.kotlin.measured
import com.ricemath.helmholtz.kotlin.meltingPressure
import com.ricemath.helmholtz.kotlin.powerTerms
import com.ricemath.helmholtz.kotlin.reducingLj
import com.ricemath.helmholtz.kotlin.sublimationPressure
import com.ricemath.helmholtz.kotlin.surfaceTension
import com.ricemath.helmholtz.kotlin.surfaceTensionDt
import com.ricemath.helmholtz.kotlin.version
import com.ricemath.helmholtz.kotlin.waterViscosity
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.concurrent.thread
import kotlin.math.abs
import java.lang.reflect.Array as JArray

private const val FUNCTIONS = "com.ricemath.helmholtz.kotlin.Functions"

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun check(ok: Boolean, what: String) {
    if (!ok) fail(what)
}

private fun functions(): Class<*> = Class.forName(FUNCTIONS)

private fun singlePrecision(m: Method): Boolean =
    m.parameterTypes.any { it == java.lang.Float.TYPE || it.typeName.contains("F32") }

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

// ---------------------------------------------------------------- coverage

private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    val pattern = Regex("\\b(rm_helmholtz_\\w+)\\(")
    Files.newDirectoryStream(Path.of("capi/include"), "ricemath_helmholtz*.h").use { headers ->
        for (header in headers) {
            pattern.findAll(Files.readString(header)).forEach { names.add(it.groupValues[1]) }
        }
    }
    return names.toList()
}

private fun listedNames(): Map<String, String> {
    val listed = linkedMapOf<String, String>()
    for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))) {
        if (line.isBlank()) continue
        val parts = line.split("\t")
        check(parts.size == 2 && parts[1].isNotBlank(), "not-in-this-package.tsv line has no reason: $line")
        listed[parts[0]] = parts[1]
    }
    return listed
}

private fun hasWrapper(name: String, methods: List<Method>): Boolean {
    val short = name.removePrefix("rm_helmholtz_")
    val stem = short.replace("_f32", "")
    if (stem.endsWith("_u")) return false
    val single = short.contains("_f32")
    return methods.any { it.name == camel(stem) && singlePrecision(it) == single }
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no C function name found in capi/include")
    val methods = functions().methods.toList()
    val listed = listedNames()
    val missing = names.filter { !hasWrapper(it, methods) && it !in listed }
    check(missing.isEmpty(), "No Kotlin call and no line in not-in-this-package.tsv: ${missing.joinToString()}")
    val stale = listed.keys.filter { it !in names || hasWrapper(it, methods) }
    check(stale.isEmpty(), "Line of not-in-this-package.tsv for a function that is absent or wrapped: ${stale.joinToString()}")
    val wrapped = names.count { hasWrapper(it, methods) }
    println("Kotlin coverage: $wrapped C functions wrapped, ${listed.size} listed with a reason")
}

// ---------------------------------------------------------------- errors

private fun errors() {
    check(errorKind(513) == ErrorKind.INVALID_INPUT, "errorKind")
    check(errorKindName(513) == "invalid_input" && version().isNotBlank(), "diagnostic exports")
    val ideal = Ideal(0.0, 0.0, 1.0, emptyArray<IdealPower>(), emptyArray<PlanckEinstein>())
    try {
        alpha0(ideal, delta = 0.0, tau = 1.0)
        fail("Expected invalid input")
    } catch (error: HelmholtzException) {
        check(
            error.kind() == ErrorKind.INVALID_INPUT && error.field() == "delta" &&
                error.position() == 1 && error.reason().isNotBlank(),
            "error fields: $error",
        )
    }
    val terms = Array(65) { PowerTerm(1.0, 1, 1.0, 0, 0.0) }
    try {
        powerTerms(terms, delta = 1.0, tau = 1.0)
        fail("Expected length error")
    } catch (error: HelmholtzException) {
        check(
            (error.set() and 3) == 3 && error.expected() == 64L && error.found() == 65L,
            "count details",
        )
    }
    val output = doubleArrayOf(123.0)
    try {
        reducingLj(doubleArrayOf(1.0), emptyArray<PureCritical>(), emptyArray<LjPair>(), output, DoubleArray(1))
        fail("Expected shape check")
    } catch (expected: IllegalArgumentException) {
        check(output[0] == 123.0, "A failed call changed the output: ${expected.message}")
    }
    try {
        measured(1.0, stdDev = -1.0)
        fail("Expected a bad standard deviation")
    } catch (error: HelmholtzException) {
        check(error.kind() == ErrorKind.BAD_STD_DEV, "bad std dev kind")
    }
    try {
        sublimationPressure(10.0)
        fail("Expected out-of-range t")
    } catch (error: HelmholtzException) {
        check(error.kind() == ErrorKind.INVALID_INPUT && error.reason().isNotEmpty(), "plain error kind")
    }
    check(alpha0(ideal, 1.0, 1.0).a.isFinite(), "The process did not recover")
    println("Kotlin errors: kinds, fields, counts, shape check and recovery passed")
}

// ---------------------------------------------------------------- replay of the fixture stream

private val NAMES = (
    "alpha0 alphar powerTerms gaussTerms nonanalyticTerms " +
        "ancillaryPressure ancillaryLiquidDensity ancillaryVaporDensity state densityPt flashPt saturationT " +
        "saturationP virialB virialC boyleTemperature surfaceTension surfaceTensionDt ancillaryPressureDt " +
        "ancillaryLiquidDensityDt ancillaryVaporDensityDt sinhCoshTerms doubleExpTerms spinodalDensities " +
        "ancillaryTemperature saturationPFromAncillary stateDerived vaporization saturationSlopes flashPh " +
        "flashPs flashTq flashPq flashTrho virialBDt jouleThomsonZeroDensity jouleThomsonInversionZeroDensity"
    ).split(" ")

private class Cursor(text: String) {
    val values: DoubleArray =
        if (text == "-") {
            DoubleArray(0)
        } else {
            text.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }
                .toDoubleArray()
        }
    var index = 0

    fun next(): Double = values[index++]

    fun scalar(type: Class<*>): Any {
        val v = next()
        return when (type) {
            java.lang.Integer.TYPE -> v.toInt()
            java.lang.Float.TYPE -> v.toFloat()
            else -> v
        }
    }

    fun terms(array: Class<*>, count: Int): Any {
        val result = JArray.newInstance(array.componentType, count)
        for (i in 0 until count) JArray.set(result, i, model(array.componentType))
        return result
    }

    fun model(type: Class<*>): Any {
        val fields = type.recordComponents
        val types = fields.map { it.type }.toTypedArray()
        val firstArray = types.indexOfFirst { it.isArray }
        val counts = IntArray(types.size)
        val args = arrayOfNulls<Any>(types.size)
        for (i in types.indices) {
            if (i == firstArray) for (k in i until types.size) counts[k] = next().toInt()
            args[i] = when {
                types[i].isArray -> terms(types[i], counts[i])
                types[i].isRecord -> model(types[i])
                else -> scalar(types[i])
            }
        }
        return type.getDeclaredConstructor(*types).newInstance(*args)
    }
}

private fun inputs(k: Int, method: Method, c: Cursor): Array<Any?> {
    val types = method.parameterTypes
    val args = arrayOfNulls<Any>(types.size)
    if (k == 21) {
        val tau = c.scalar(types[2])
        args[0] = c.terms(types[0], c.next().toInt())
        args[1] = c.terms(types[1], (c.values.size - c.index) / 2)
        args[2] = tau
    } else if (types[0].isArray) {
        for (i in 1 until types.size) args[i] = c.scalar(types[i])
        val width = types[0].componentType.recordComponents.size
        args[0] = c.terms(types[0], (c.values.size - c.index) / width)
    } else {
        args[0] = c.model(types[0])
        if (k == 25) {
            val min = c.scalar(types[4])
            val pressure = c.scalar(types[5])
            args[1] = c.terms(types[1], c.next().toInt())
            args[2] = c.terms(types[2], c.next().toInt())
            args[3] = c.terms(types[3], (c.values.size - c.index) / 2)
            args[4] = min
            args[5] = pressure
        } else {
            for (i in 1 until args.size) args[i] = c.scalar(types[i])
        }
    }
    check(c.index == c.values.size, "Unconsumed fixture input")
    return args
}

private fun flatten(value: Any, out: MutableList<Double>) {
    when {
        value is Number -> out.add(value.toDouble())
        value.javaClass.isArray -> for (i in 0 until JArray.getLength(value)) flatten(JArray.get(value, i), out)
        else -> for (field in value.javaClass.recordComponents) flatten(field.accessor.invoke(value), out)
    }
}

private fun sameBits(a: Double, b: Double): Boolean =
    java.lang.Double.doubleToLongBits(a) == java.lang.Double.doubleToLongBits(b)

private fun replayRow(line: String) {
    val row = line.split("\t")
    val k = row[2].toInt()
    val f32 = row[1] == "24"
    val method = functions().methods.first {
        it.returnType != Uncertain::class.java && it.name == NAMES[k] && singlePrecision(it) == f32
    }
    val args = inputs(k, method, Cursor(row[4]))
    val code = row[6].toInt()
    try {
        val result = method.invoke(null, *args)
        check(code == 0, "Expected native rejection: $line")
        val actual = mutableListOf<Double>()
        if (k == 33) {
            val p = result.javaClass.getMethod("phase").invoke(result) as Int
            actual.add(p.toDouble())
            if (p != 0) flatten(result.javaClass.getMethod("quality").invoke(result), actual)
            flatten(result.javaClass.getMethod(if (p == 0) "state" else "flash").invoke(result), actual)
        } else {
            flatten(result, actual)
        }
        val expected = Cursor(row[5])
        check(actual.size == expected.values.size, "Result shape: $line")
        for (value in actual) {
            val want = expected.next()
            check(sameBits(value, want), "${method.name} got $value expected $want: ${row[3]}")
        }
    } catch (e: InvocationTargetException) {
        val fault = e.cause as? HelmholtzException ?: throw e
        val field = fault.field().ifEmpty { "-" }
        check(code != 0 && fault.kind().ordinal == (code and 255) && field == row[7], "Wrong native error: $line")
        check(fault.message!!.contains(fault.kind().name), "Missing error kind")
    }
}

private fun replayFixtures(path: String): Set<String> {
    val lines = Files.readAllLines(Path.of(path))
    var count = 0
    val seen = mutableSetOf<String>()
    for (line in lines) {
        if (line.startsWith("END ")) {
            check(line.substring(4).toInt() == count, "END count")
        } else {
            replayRow(line)
            val r = line.split("\t")
            seen.add(NAMES[r[2].toInt()] + (if (r[1] == "24") ":f32" else ":f64"))
            count++
        }
    }
    check(lines.isNotEmpty() && lines.last() == "END $count", "Missing END")
    val samples = lines.filter { it.startsWith("R\t") && it.split("\t")[6] == "0" }.take(16)
    val failures = ConcurrentLinkedQueue<Throwable>()
    val threads = (0 until 4).map {
        thread {
            try {
                for (sample in samples) replayRow(sample)
            } catch (e: Throwable) {
                failures.add(e)
            }
        }
    }
    threads.forEach { it.join() }
    failures.peek()?.let { throw it }
    println("Kotlin replay: $count fixture rows with equal bits; four threads passed")
    return seen
}

// ---------------------------------------------------------------- replay of the uncertain reference table

private val TERMS = arrayOf(AncillaryTerm(-4.0, 1.5), AncillaryTerm(1.25, 2.5), AncillaryTerm(0.75, 1.75))
private const val TC = 250.0
private const val XC = 2.0e6

private fun ice(name: String): Int = when (name.removePrefix("melting_pressure_")) {
    "Ih" -> 0
    "III" -> 1
    "V" -> 2
    "VI" -> 3
    else -> 4
}

private fun plainCall(name: String, t: Double): Double = when (name) {
    "ancillary_pressure" -> ancillaryPressure(TERMS, tCrit = TC, pCrit = XC, t = t)
    "ancillary_pressure_dt" -> ancillaryPressureDt(TERMS, tCrit = TC, pCrit = XC, t = t)
    "ancillary_liquid_density" -> ancillaryLiquidDensity(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_liquid_density_dt" -> ancillaryLiquidDensityDt(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_vapor_density" -> ancillaryVaporDensity(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_vapor_density_dt" -> ancillaryVaporDensityDt(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "surface_tension" -> surfaceTension(TERMS, tCrit = TC, t = t)
    "surface_tension_dt" -> surfaceTensionDt(TERMS, tCrit = TC, t = t)
    "sublimation_pressure" -> sublimationPressure(t)
    else -> meltingPressure(ice(name), t)
}

private fun measuredCall(name: String, t: Measured): Uncertain = when (name) {
    "ancillary_pressure" -> ancillaryPressure(TERMS, tCrit = TC, pCrit = XC, t = t)
    "ancillary_pressure_dt" -> ancillaryPressureDt(TERMS, tCrit = TC, pCrit = XC, t = t)
    "ancillary_liquid_density" -> ancillaryLiquidDensity(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_liquid_density_dt" -> ancillaryLiquidDensityDt(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_vapor_density" -> ancillaryVaporDensity(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "ancillary_vapor_density_dt" -> ancillaryVaporDensityDt(TERMS, tCrit = TC, rhoCrit = XC, t = t)
    "surface_tension" -> surfaceTension(TERMS, tCrit = TC, t = t)
    "surface_tension_dt" -> surfaceTensionDt(TERMS, tCrit = TC, t = t)
    "sublimation_pressure" -> sublimationPressure(t)
    else -> meltingPressure(ice(name), t)
}

private fun close(a: Double, b: Double): Boolean = abs(a - b) <= 1e-9 * abs(b)

private fun replayReference(path: String): Set<String> {
    var rows = 0
    val names = mutableSetOf("waterViscosity")
    for (line in Files.readAllLines(Path.of(path))) {
        val f = line.split("\t")
        if (f[0] != "anc" && f[0] != "wat") continue
        val t = f[2].toDouble()
        val r = measuredCall(f[1], measured(t, f[3].toDouble()))
        check(sameBits(r.value(), plainCall(f[1], t)), "$line value bits")
        check(close(r.stdDev(), f[5].toDouble()), "$line stdDev ${r.stdDev()}")
        check(close(r.gradient()[0], f[4].toDouble()), "$line gradient ${r.gradient()[0]}")
        names.add(if (f[1].startsWith("melting_pressure")) "meltingPressure" else camel(f[1]))
        rows++
    }
    check(rows > 0, "no row of the reference table was replayed")
    val d = sublimationPressure(250.0)
    val s = sublimationPressure(250.0f)
    check(d > 0 && s > 0 && waterViscosity(300.0, 900.0) > 0 && waterViscosity(300.0f, 900.0f) > 0, "plain calls")
    check(abs(s - d) <= 1e-5 * d, "float close to double")
    println("Kotlin reference replay: $rows rows; value bits equal, standard deviation and gradient within 1e-9")
    return names
}

// ---------------------------------------------------------------- replay of the mixture streams

private fun adapt(value: Any, type: Class<*>): Any {
    if (type == java.lang.Float.TYPE) return (value as Number).toFloat()
    if (type.isArray) {
        val n = JArray.getLength(value)
        val a = JArray.newInstance(type.componentType, n)
        for (i in 0 until n) JArray.set(a, i, adapt(JArray.get(value, i), type.componentType))
        return a
    }
    if (type.isRecord) {
        val source = value.javaClass.recordComponents
        val types = type.recordComponents.map { it.type }.toTypedArray()
        val args = Array(types.size) { adapt(source[it].accessor.invoke(value), types[it]) }
        return type.getDeclaredConstructor(*types).newInstance(*args)
    }
    return value
}

private fun replayMixtures(paths: List<String>): Set<String> {
    val names = mutableSetOf<String>()
    val pure = arrayOf(PureCritical(200.0, 8000.0), PureCritical(300.0, 5000.0))
    val power = arrayOf(PowerTerm(-0.5, 1, 1.25, 0, 0.0))
    val ideal = Ideal(1.0, -2.0, 2.5, emptyArray<IdealPower>(), emptyArray<PlanckEinstein>())
    val residual = Residual(power, emptyArray<GaussTerm>(), emptyArray<NonanalyticTerm>())
    val components = arrayOf(Component(pure[0], ideal, residual), Component(pure[1], ideal, residual))
    val pairs = arrayOf(DeparturePair(0.75, power, arrayOf(GergTerm(0.25, 2, 0.5, 1.0, 0.5, 0.5, 0.5))))
    var calls = 0
    for (precision in 0..1) {
        val lines = Files.readAllLines(Path.of(paths[precision]))
        check(lines.size == 5, "Incomplete C mixture stream")
        for (line in lines) {
            val words = line.split(" ")
            val name = words[0]
            val x = doubleArrayOf(0.25, 0.75)
            val a = doubleArrayOf(Double.NaN, Double.NaN)
            val b = a.clone()
            val reducing = Reducing(275.0, 5500.0)
            val inputs: Array<Any> = when (name) {
                "reducingGerg" -> arrayOf(x, pure, arrayOf(GergPair(1.25, 0.875, 0.75, 1.125)), a, b)
                "reducingLj" -> arrayOf(x, pure, arrayOf(LjPair(-12.5, 0.000015)), a, b)
                "departure" -> arrayOf(x, pairs, 0.5, 1.25, a)
                "mixtureAlpha" -> arrayOf(x, components, reducing, 0.5, 1.25, a, b)
                "mixtureAlphaDeparture" -> arrayOf(x, components, reducing, 0.5, 1.25, a, b, pairs)
                else -> fail(name)
            }
            val first = if (precision == 1) FloatArray::class.java else DoubleArray::class.java
            val method = functions().methods.first { it.name == name && it.parameterTypes[0] == first }
            val types = method.parameterTypes
            val adapted = Array(inputs.size) { adapt(inputs[it], types[it]) }
            val actual = mutableListOf<Double>()
            flatten(method.invoke(null, *adapted), actual)
            val start = if (name.startsWith("reducing")) 3 else if (name == "departure") 4 else 5
            flatten(adapted[start], actual)
            if (name != "departure") flatten(adapted[start + 1], actual)
            check(actual.size == words.size - 1, "Shape $name")
            for (i in actual.indices) check(sameBits(actual[i], words[i + 1].toDouble()), "$name result $i")
            val original = mutableListOf<Double>()
            flatten(adapted[0], original)
            check(original.size == 2 && original[0] == 0.25 && original[1] == 0.75, "Composition changed")
            names.add(name)
            calls++
        }
    }
    println("Kotlin mixtures: $calls calls and derivative slices match C bits")
    return names
}

private fun replay(args: List<String>) {
    check(args.size == 4, "usage: replay fixture-stream reference-table mixture-f64 mixture-f32")
    val seen = replayFixtures(args[0])
    val replayed = seen.map { it.substringBefore(':') }.toMutableSet()
    replayed.addAll(replayReference(args[1]))
    replayed.addAll(replayMixtures(args.subList(2, 4)))
    val all = functions().methods.filter { it.declaringClass.name == FUNCTIONS && !it.name.contains('$') }.map { it.name }.toSet()
    for (name in all.sorted()) {
        val both = seen.contains("$name:f64") && seen.contains("$name:f32")
        if (!both && name !in replayed) {
            println("no replay data: $name (no row for it in the fixture stream, the reference table or the mixture streams)")
        }
    }
}

// ---------------------------------------------------------------- page

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    val lines = text.lines()
    check(!lines.contains("<!-- package: in preparation -->"), "The page still says: in preparation")
    for (required in listOf("## Release notes", "<!-- user-page -->", "## Errors", "**Languages:**", "<!-- functions:begin -->")) {
        check(lines.any { it.startsWith(required) }, "Missing $required")
    }
    for (banned in listOf("Maven Central", "Packagist", "NuGet", "Swift package index")) {
        check(!text.contains(banned), "The page names $banned")
    }
    val names = functions().methods.filter { it.declaringClass.name == FUNCTIONS && !it.name.contains('$') }.map { it.name }.toSet()
    check(names.isNotEmpty(), "no function in the package")
    for (name in names) {
        val base = name.removeSuffix("Propagate")
        check(text.contains("| `$base` |") && lines.contains("### $base"), "The page has no line for $name")
    }
    val generator = ProcessBuilder("python3", "-I", "tools/gen_kotlin.py", "--check").inheritIO().start()
    check(generator.waitFor() == 0, "tools/gen_kotlin.py --check found a difference")
    val pages = ProcessBuilder("python3", "tools/check_pages.py").inheritIO().start()
    check(pages.waitFor() == 0, "tools/check_pages.py failed")
    println("Kotlin page: every function has a table line and a section; generator and page check agree")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> fail("usage: TestMain coverage|replay|errors|page")
    }
}
