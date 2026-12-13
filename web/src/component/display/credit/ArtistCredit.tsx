import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import { For, Show } from "solid-js"

import type { CreditedArtist } from "~/hey-api"

const styles = stylex.create({
	credit: { overflowWrap: "anywhere" },
})

type ArtistCreditProps = {
	artists: CreditedArtist[] | undefined
	plain?: boolean
	styles?: StyleXStyles
}

export function ArtistCredit(props: ArtistCreditProps) {
	return (
		<span {...stylex.attrs(styles.credit)}>
			<For each={props.artists}>
				{(artist, index) => {
					const name = () => artist.credit_name ?? artist.name
					const separator = () =>
						index() + 1 === props.artists?.length ? "" : ", "

					return (
						<>
							<Show
								when={!props.plain}
								fallback={name()}
							>
								<Link
									to="/artist/$id"
									params={{ id: artist.id.toString() }}
									title={artist.name}
									{...stylex.attrs(props.styles)}
								>
									{name()}
								</Link>
							</Show>
							{artist.join_phrase ?? separator()}
						</>
					)
				}}
			</For>
		</span>
	)
}
