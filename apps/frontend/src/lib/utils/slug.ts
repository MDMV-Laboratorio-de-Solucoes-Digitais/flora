/**
 * Normaliza um nome de exibição em slug URL-friendly (minúsculo, sem
 * acentos, separado por hífens) para o corpo de criação de organização.
 * O servidor trata o slug como identificador único opaco; isto só o mantém
 * legível e previsível enquanto o usuário digita.
 */
export function slugify(value: string): string {
	return value
		.normalize('NFD')
		.replaceAll(/\p{M}/gu, '')
		.toLowerCase()
		.replaceAll(/[^a-z0-9]+/g, '-')
		.replaceAll(/^-+|-+$/g, '');
}
