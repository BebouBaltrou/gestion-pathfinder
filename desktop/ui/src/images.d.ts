// Images importées par le code (copiées dans dist/ par esbuild) : l'import donne leur adresse.
declare module "*.jpg" {
  const adresse: string;
  export default adresse;
}
