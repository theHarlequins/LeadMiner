/** @type {import('tailwindcss').Config} */
export default {
    content: [
        "./index.html",
        "./src/**/*.{js,ts,jsx,tsx}",
    ],
    theme: {
        extend: {
            colors: {
                // Neumorphism Dark Theme
                'neu-bg': '#1a1a2e',
                'neu-surface': '#16213e',
                'neu-light': '#0f3460',
                'neu-dark': '#0a0a15',
                'accent': '#00d4ff',
                'accent-hover': '#00b8e0',
                // Price segment colors
                'price-low': '#22c55e',
                'price-mid': '#3b82f6',
                'price-premium': '#f59e0b',
                'price-luxury': '#a855f7',
            },
            boxShadow: {
                // Neumorphism shadows
                'neu-inset': 'inset 5px 5px 10px #0a0a15, inset -5px -5px 10px #2a2a4e',
                'neu-raised': '5px 5px 15px #0a0a15, -5px -5px 15px #2a2a4e',
                'neu-pressed': 'inset 3px 3px 6px #0a0a15, inset -3px -3px 6px #2a2a4e',
                'glow': '0 0 20px rgba(0, 212, 255, 0.3)',
            },
            fontFamily: {
                'sans': ['Inter', 'system-ui', 'sans-serif'],
            },
            animation: {
                'pulse-glow': 'pulse-glow 2s ease-in-out infinite',
                'slide-up': 'slide-up 0.3s ease-out',
            },
            keyframes: {
                'pulse-glow': {
                    '0%, 100%': { boxShadow: '0 0 10px rgba(0, 212, 255, 0.2)' },
                    '50%': { boxShadow: '0 0 25px rgba(0, 212, 255, 0.5)' },
                },
                'slide-up': {
                    '0%': { transform: 'translateY(10px)', opacity: '0' },
                    '100%': { transform: 'translateY(0)', opacity: '1' },
                },
            },
        },
    },
    plugins: [],
}
