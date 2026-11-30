import type { CSSProperties } from 'react';
import wizard from '../../assets/mascot/party-wizard.webp';
import './WizardMascot.css';

// Where things sit on the picture (fractions of the 744x760 canvas).
const STAFF_TIP = { x: 0.18, y: 0.5 };
const HAND = { x: 0.73, y: 0.71 };

interface Spark {
	x: number;
	y: number;
	/** Size, as a fraction of the mascot's width. */
	size: number;
	color: string;
	delay: number;
}

// Twinkles around the staff's tip and the open hand, one after another.
const SPARKS: readonly Spark[] = [
	{ x: 0.08, y: 0.42, size: 0.07, color: 'var(--kg-px-light)', delay: 0 },
	{ x: 0.24, y: 0.38, size: 0.05, color: 'var(--kg-px-pink)', delay: 0.5 },
	{ x: 0.1, y: 0.58, size: 0.045, color: 'var(--kg-px-sky)', delay: 1 },
	{ x: 0.28, y: 0.55, size: 0.035, color: 'var(--kg-px-sun)', delay: 1.6 },
	{ x: 0.88, y: 0.6, size: 0.06, color: 'var(--kg-px-light)', delay: 0.3 },
	{ x: 0.92, y: 0.78, size: 0.045, color: 'var(--kg-px-pink)', delay: 1.2 },
	{ x: 0.62, y: 0.6, size: 0.035, color: 'var(--kg-px-sky)', delay: 1.9 },
	{ x: 0.2, y: 0.86, size: 0.04, color: 'var(--kg-px-purple)', delay: 0.8 },
];

/** A four-pointed sparkle, drawn like the chibi: flat colour inside an ink outline. */
function SparkGlyph() {
	return (
		<svg viewBox="0 0 24 24" className="wizard-spark-glyph">
			<path d="M12 1.5 C13 8.5 15.5 11 22.5 12 C15.5 13 13 15.5 12 22.5 C11 15.5 8.5 13 1.5 12 C8.5 11 11 8.5 12 1.5 Z" />
		</svg>
	);
}

/** Discord's logo (Clyde), as Discord's brand kit draws it. */
export function DiscordLogo({ className }: { className?: string }) {
	return (
		<svg viewBox="0 0 24 24" className={className} aria-hidden="true">
			<path d="M20.32 4.37a19.8 19.8 0 0 0-4.89-1.52.07.07 0 0 0-.08.04c-.21.38-.44.87-.61 1.25a18.27 18.27 0 0 0-5.49 0 12.64 12.64 0 0 0-.62-1.25.08.08 0 0 0-.08-.04 19.74 19.74 0 0 0-4.88 1.52.07.07 0 0 0-.03.03C.53 9.05-.32 13.58.1 18.06a.08.08 0 0 0 .03.06 19.9 19.9 0 0 0 5.99 3.03.08.08 0 0 0 .08-.03c.46-.63.87-1.3 1.23-1.99a.08.08 0 0 0-.04-.11 13.1 13.1 0 0 1-1.87-.89.08.08 0 0 1-.01-.13l.37-.29a.07.07 0 0 1 .08-.01c3.93 1.79 8.18 1.79 12.06 0a.07.07 0 0 1 .08.01l.37.29a.08.08 0 0 1-.01.13 12.3 12.3 0 0 1-1.87.89.08.08 0 0 0-.04.11c.36.7.77 1.36 1.22 1.99a.08.08 0 0 0 .09.03 19.84 19.84 0 0 0 6-3.03.08.08 0 0 0 .03-.06c.5-5.18-.84-9.67-3.55-13.66a.06.06 0 0 0-.03-.03ZM8.02 15.33c-1.18 0-2.16-1.09-2.16-2.42s.96-2.42 2.16-2.42c1.21 0 2.18 1.1 2.16 2.42 0 1.33-.96 2.42-2.16 2.42Zm7.97 0c-1.18 0-2.15-1.09-2.15-2.42s.95-2.42 2.15-2.42c1.21 0 2.18 1.1 2.16 2.42 0 1.33-.95 2.42-2.16 2.42Z" />
		</svg>
	);
}

/** The orb of light over the open hand: a bright core inside a slowly turning ring of runes. */
function SpellOrb() {
	return (
		<span className="wizard-orb">
			<span className="wizard-orb-core" />
			<svg viewBox="0 0 40 40" className="wizard-orb-runes">
				<circle cx="20" cy="20" r="15" />
				{Array.from({ length: 8 }, (_, i) => (
					<path
						key={i}
						d="M20 2.5 l1.6 2.6 l-1.6 2.6 l-1.6 -2.6 Z"
						transform={`rotate(${i * 45} 20 20)`}
					/>
				))}
			</svg>
		</span>
	);
}

/** The board the wizard levitates when Discord isn't connected yet: a sketched sign with Discord's logo. */
function DiscordBoard() {
	return (
		<span className="wizard-board">
			<span className="wizard-board-card">
				<DiscordLogo className="wizard-board-logo" />
			</span>
			<span className="wizard-board-beam" />
		</span>
	);
}

/**
 * The Party chibi, dressed as a wizard. The magic is drawn over the picture: an aura that breathes behind him,
 * sparkles round the staff and the hand, crescents circling his feet, and over his open hand a spell orb (or, with
 * `board`, the Discord sign he levitates while the account isn't connected).
 */
function WizardMascot({
	board = false,
	className = '',
}: {
	board?: boolean;
	className?: string;
}) {
	const anchor = (point: { x: number; y: number }) =>
		({ left: `${point.x * 100}%`, top: `${point.y * 100}%` }) as CSSProperties;
	return (
		<div className={`wizard-mascot ${className}`} aria-hidden="true">
			<span className="wizard-aura" />
			<svg viewBox="0 0 100 24" className="wizard-swoosh wizard-swoosh-back">
				<ellipse cx="50" cy="12" rx="44" ry="8" />
			</svg>
			<img
				className="wizard-body"
				src={wizard}
				alt=""
				draggable={false}
				decoding="async"
			/>
			<svg viewBox="0 0 100 24" className="wizard-swoosh wizard-swoosh-front">
				<ellipse cx="50" cy="12" rx="44" ry="8" />
			</svg>
			<span className="wizard-staff-glow" style={anchor(STAFF_TIP)} />
			<span className="wizard-hand" style={anchor(HAND)}>
				{board ? <DiscordBoard /> : <SpellOrb />}
			</span>
			{SPARKS.map((spark, i) => (
				<span
					key={i}
					className="wizard-spark"
					style={
						{
							...anchor(spark),
							width: `${spark.size * 100}%`,
							'--spark-color': spark.color,
							animationDelay: `${spark.delay}s`,
						} as CSSProperties
					}
				>
					<SparkGlyph />
				</span>
			))}
		</div>
	);
}

export default WizardMascot;
