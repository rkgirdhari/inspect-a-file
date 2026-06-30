<script lang="ts">
    export let score: number = 0;

    $: color = (() => {
        if (score >= 91) return '#22c55e';   // Excellent
        if (score >= 76) return '#84cc16';   // Good
        if (score >= 51) return '#eab308';   // Fair
        if (score >= 26) return '#f97316';   // Poor
        return '#ef4444';                    // Critical
    })();

    $: label = (() => {
        if (score >= 91) return 'Excellent';
        if (score >= 76) return 'Good';
        if (score >= 51) return 'Fair';
        if (score >= 26) return 'Poor';
        return 'Critical';
    })();

    const size = 200;
    const cx = size / 2;
    const cy = size / 2;
    const r = 70;
    const strokeW = 14;
    const circumference = 2 * Math.PI * r;

    $: dashoffset = circumference - (score / 100) * circumference;
</script>

<div class="flex flex-col items-center p-4">
    <svg width={size} height={size} viewBox="0 0 {size} {size}">
        <!-- Background arc -->
        <circle
            cx={cx} cy={cy} r={r}
            fill="none"
            stroke="#374151"
            stroke-width={strokeW}
        />
        <!-- Score arc -->
        <circle
            cx={cx} cy={cy} r={r}
            fill="none"
            stroke={color}
            stroke-width={strokeW}
            stroke-linecap="round"
            stroke-dasharray={circumference}
            stroke-dashoffset={dashoffset}
            transform="rotate(-90 {cx} {cy})"
            style="transition: stroke-dashoffset 0.6s ease;"
        />
        <!-- Score text -->
        <text x={cx} y={cy - 8} text-anchor="middle" fill="white" font-size="36" font-weight="bold">{score}</text>
        <text x={cx} y={cy + 16} text-anchor="middle" fill="#9ca3af" font-size="12">/100</text>
        <text x={cx} y={cy + 36} text-anchor="middle" fill={color} font-size="13" font-weight="600">{label}</text>
    </svg>
    <p class="text-sm text-gray-400">Security Score</p>
</div>
