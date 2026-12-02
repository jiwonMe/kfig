function downloadBlob(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

export function downloadSvg(svg: string) {
  downloadBlob(new Blob([svg], { type: "image/svg+xml" }), "figure.svg");
}

/** Strip foreignObject nodes that taint canvas export after KaTeX DOM injection. */
function svgForRasterExport(svg: string): string {
  try {
    const doc = new DOMParser().parseFromString(svg, "image/svg+xml");
    doc.querySelectorAll("foreignObject").forEach((n) => n.remove());
    return new XMLSerializer().serializeToString(doc.documentElement);
  } catch {
    return svg;
  }
}

export function downloadPng(svg: string) {
  const safe = svgForRasterExport(svg);
  const img = new Image();
  const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(safe)}`;
  img.onload = () => {
    const canvas = document.createElement("canvas");
    canvas.width = img.naturalWidth || 800;
    canvas.height = img.naturalHeight || 600;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(img, 0, 0);
    canvas.toBlob((blob) => {
      if (blob) downloadBlob(blob, "figure.png");
    });
  };
  img.src = url;
}