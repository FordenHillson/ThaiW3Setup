import steamLibraryHeroImg from "../assets/wizard_bg/steam_library_hero.webp";

export function AmbientBottomBackdrop() {
  return (
    <div className="tw-bottom-hero-backdrop" aria-hidden="true">
      <img src={steamLibraryHeroImg} alt="" className="tw-bottom-hero-img" />
    </div>
  );
}
